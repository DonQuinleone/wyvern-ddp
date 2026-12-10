use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::cdtext;
use crate::disc::{Disc, DiscTrack};
use crate::error::IoContext;
use crate::msf::BYTES_PER_SECTOR;
use crate::{Error, Result};

#[derive(Debug, Clone)]
pub struct DdpImage {
    pub dir: PathBuf,
    pub id: Record,
    pub map: Vec<Record>,
    pub pq: Vec<PqEntry>,
    pub pq_file: Option<PathBuf>,
    pub cdtext: Option<cdtext::Decoded>,
    pub cdtext_file: Option<PathBuf>,
    pub image_file: Option<PathBuf>,
    pub image_sectors: u32,
    /// Absolute frame of the first sector in the image (pregap not in the data stream).
    pub image_start: u32,
    /// Byte offset of the audio inside the image file.
    pub image_offset: u64,
}

/// Finds a file in `dir` by name, ignoring case.
pub(crate) fn find_file(dir: &Path, name: &str) -> Option<PathBuf> {
    let direct = dir.join(name);
    if direct.is_file() {
        return Some(direct);
    }
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case(name))
        })
}

/// Reads and decodes a DDP fileset without checking it; see [`super::verify`] for checks.
pub fn read(dir: &Path) -> Result<DdpImage> {
    let id_path = find_file(dir, DDPID_FILE)
        .ok_or_else(|| Error::Ddp(format!("no DDPID file in {}", dir.display())))?;
    let id_bytes = fs::read(&id_path).at(&id_path)?;
    if id_bytes.len() < ID_LEN {
        return Err(Error::Ddp(format!(
            "DDPID is {} bytes, expected 128",
            id_bytes.len()
        )));
    }
    let id = Record::from_bytes(&ID_FIELDS, &id_bytes[..ID_LEN]);

    let ms_path = find_file(dir, DDPMS_FILE)
        .ok_or_else(|| Error::Ddp(format!("no DDPMS file in {}", dir.display())))?;
    let ms_bytes = fs::read(&ms_path).at(&ms_path)?;
    if ms_bytes.is_empty() || ms_bytes.len() % MS_LEN != 0 {
        return Err(Error::Ddp(format!(
            "DDPMS is {} bytes, not a multiple of 128",
            ms_bytes.len()
        )));
    }
    let map: Vec<Record> = ms_bytes
        .chunks(MS_LEN)
        .map(|c| Record::from_bytes(&MS_FIELDS, c))
        .collect();

    let mut img = DdpImage {
        dir: dir.to_path_buf(),
        id,
        map: map.clone(),
        pq: Vec::new(),
        pq_file: None,
        cdtext: None,
        cdtext_file: None,
        image_file: None,
        image_sectors: 0,
        image_start: 0,
        image_offset: 0,
    };

    for packet in &map {
        let file = packet.get("DSI");
        let sub = packet.get("SUB");
        match packet.get("DST").as_str() {
            "S0" if sub == "PQ DESCR" || sub == "PQDESCR" => {
                let path = find_file(dir, &file)
                    .ok_or_else(|| Error::Ddp(format!("PQ descriptor file {file} is missing")))?;
                let bytes = fs::read(&path).at(&path)?;
                if bytes.len() % PQ_LEN != 0 {
                    return Err(Error::Ddp(format!(
                        "{file} is {} bytes, not a multiple of 64",
                        bytes.len()
                    )));
                }
                img.pq = bytes
                    .chunks(PQ_LEN)
                    .enumerate()
                    .map(|(i, c)| {
                        PqEntry::decode(&Record::from_bytes(&PQ_FIELDS, c))
                            .map_err(|e| Error::Ddp(format!("{file} entry {}: {e}", i + 1)))
                    })
                    .collect::<Result<_>>()?;
                img.pq_file = Some(path);
            }
            "S0" if sub == "CDTEXT" => {
                let path = find_file(dir, &file)
                    .ok_or_else(|| Error::Ddp(format!("CD-Text file {file} is missing")))?;
                let bytes = fs::read(&path).at(&path)?;
                img.cdtext = Some(cdtext::decode(&bytes)?);
                img.cdtext_file = Some(path);
            }
            "D0" | "D2" if img.image_file.is_none() => {
                if !matches!(packet.get("CDM").as_str(), "DA" | "") {
                    return Err(Error::Ddp(format!(
                        "{file} is CD mode \"{}\", only audio (DA) is supported",
                        packet.get("CDM")
                    )));
                }
                let path = find_file(dir, &file)
                    .ok_or_else(|| Error::Ddp(format!("audio data file {file} is missing")))?;
                img.image_offset = packet.num("OFS").unwrap_or(0) as u64;
                let len = fs::metadata(&path).at(&path)?.len();
                img.image_sectors = match packet.num("DSL") {
                    Some(n) => n,
                    None => ((len - img.image_offset) / BYTES_PER_SECTOR) as u32,
                };
                img.image_start = packet.num("PRE1").unwrap_or(0);
                img.image_file = Some(path);
            }
            _ => {}
        }
    }
    if img.pq.is_empty() {
        return Err(Error::Ddp("no PQ descriptor listed in DDPMS".into()));
    }
    Ok(img)
}

impl DdpImage {
    pub fn version(&self) -> String {
        self.id.get("DDPID")
    }

    pub fn upc(&self) -> Option<String> {
        let id = self.id.get("UPC");
        let pq = self
            .pq
            .iter()
            .map(|e| e.upc.clone())
            .find(|u| !u.is_empty());
        Some(id).filter(|u| !u.is_empty()).or(pq)
    }

    /// Converts the PQ descriptor into a disc layout.
    pub fn disc(&self) -> Result<Disc> {
        let mut tracks: Vec<DiscTrack> = Vec::new();
        let mut current: Option<u8> = None;
        let mut lead_out = None;
        for e in &self.pq {
            let Some(n) = e.track else {
                lead_out.get_or_insert(e.frame);
                continue;
            };
            if n == 0 {
                continue;
            }
            if current != Some(n) {
                if n as usize != tracks.len() + 1 {
                    return Err(Error::Ddp(format!(
                        "track {n} follows track {}",
                        tracks.len()
                    )));
                }
                tracks.push(DiscTrack {
                    pregap: None,
                    start: e.frame,
                    indexes: Vec::new(),
                    isrc: None,
                    copy_permitted: false,
                    pre_emphasis: false,
                });
                current = Some(n);
            }
            let t = tracks.last_mut().unwrap();
            if let Some(c) = e.control {
                t.pre_emphasis = c & 0x10 != 0;
                t.copy_permitted = c & 0x20 != 0;
            }
            if !e.isrc.is_empty() && t.isrc.is_none() {
                t.isrc = Some(e.isrc.clone());
            }
            match e.index {
                0 => t.pregap = Some(e.frame),
                1 => t.start = e.frame,
                _ => {
                    if t.indexes.last() != Some(&e.frame) {
                        t.indexes.push(e.frame)
                    }
                }
            }
        }
        if let Some(t) = tracks.first_mut() {
            // Track 1's pregap is the mandatory start of the program area.
            if t.pregap == Some(0) {
                t.pregap = None;
            }
        }
        for t in &mut tracks {
            if t.pregap == Some(t.start) {
                t.pregap = None;
            }
        }
        let lead_out = lead_out
            .or_else(|| (self.image_sectors > 0).then_some(self.image_start + self.image_sectors))
            .ok_or_else(|| Error::Ddp("PQ descriptor has no lead-out entry".into()))?;
        Ok(Disc {
            tracks,
            lead_out,
            upc: self.upc(),
            cdtext: self.cdtext.as_ref().map(|d| d.text.clone()),
        })
    }
}
