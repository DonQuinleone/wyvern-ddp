use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use md5::{Digest, Md5};
use serde::Serialize;

use super::read::find_file;
use super::*;
use crate::msf::{BYTES_PER_SECTOR, Msf};
use crate::{codes, validate};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Ok,
    Warning,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub level: Level,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Report {
    pub findings: Vec<Finding>,
}

impl Report {
    fn add(&mut self, level: Level, message: impl Into<String>) {
        self.findings.push(Finding {
            level,
            message: message.into(),
        });
    }

    pub fn worst(&self) -> Level {
        self.findings
            .iter()
            .map(|f| f.level)
            .max()
            .unwrap_or(Level::Ok)
    }

    pub fn errors(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|f| f.level == Level::Error)
    }
}

/// Checks a DDP fileset: structure, field formats, timing, codes, CD-Text CRCs and any
/// md5sum-style checksum files. `progress` receives the fraction of checksum bytes read.
pub fn verify(dir: &Path, progress: &mut dyn FnMut(f32)) -> (Report, Option<DdpImage>) {
    let mut r = Report::default();
    let img = match read::read(dir) {
        Ok(i) => i,
        Err(e) => {
            r.add(Level::Error, e.to_string());
            return (r, None);
        }
    };

    let version = img.version();
    match version.as_str() {
        "DDP 2.00" => r.add(Level::Ok, "DDPID: DDP 2.00"),
        "DDP 1.00" | "DDP 1.01" => {
            r.add(Level::Ok, format!("DDPID: {version} (no CD-Text support)"))
        }
        v => r.add(Level::Error, format!("DDPID: unknown version \"{v}\"")),
    }
    match img.id.get("TYPE").as_str() {
        "CD" | "" => {}
        t => r.add(Level::Error, format!("DDPID: media type \"{t}\" is not CD")),
    }

    for (i, p) in img.map.iter().enumerate() {
        if p.raw("MPV") != "VVVM" {
            r.add(
                Level::Error,
                format!("DDPMS packet {}: does not start with VVVM", i + 1),
            );
            continue;
        }
        let name = p.get("DSI");
        let Some(path) = find_file(dir, &name) else {
            r.add(
                Level::Error,
                format!("DDPMS lists {name}, which is missing"),
            );
            continue;
        };
        let len = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        match p.get("DST").as_str() {
            "D0" | "D2" => {
                let expected = p.num("DSL").map(|n| n as u64 * BYTES_PER_SECTOR);
                let ofs = p.num("OFS").unwrap_or(0) as u64;
                match expected {
                    Some(e) if e + ofs == len => r.add(
                        Level::Ok,
                        format!(
                            "{name}: {} sectors ({})",
                            e / BYTES_PER_SECTOR,
                            Msf::from_frames((e / BYTES_PER_SECTOR) as u32)
                        ),
                    ),
                    Some(e) => r.add(
                        Level::Error,
                        format!("{name}: DDPMS says {e} bytes, file has {len}"),
                    ),
                    None if len % BYTES_PER_SECTOR != 0 => r.add(
                        Level::Error,
                        format!("{name}: {len} bytes is not a whole number of 2352-byte sectors"),
                    ),
                    None => {}
                }
            }
            "S0" => match p.num("DSL") {
                Some(n) if n as u64 == len => {}
                Some(n) => r.add(
                    Level::Error,
                    format!("{name}: DDPMS says {n} bytes, file has {len}"),
                ),
                None => {}
            },
            d => r.add(
                Level::Warning,
                format!("DDPMS packet {}: unknown stream type \"{d}\"", i + 1),
            ),
        }
    }

    // PQ descriptor
    let upc_id = img.id.get("UPC");
    let mut upcs: Vec<String> = img
        .pq
        .iter()
        .map(|e| e.upc.clone())
        .filter(|u| !u.is_empty())
        .collect();
    upcs.dedup();
    if !upc_id.is_empty()
        && let Err(e) = codes::normalize_upc_ean(&upc_id)
    {
        r.add(Level::Error, format!("DDPID UPC/EAN {upc_id}: {e}"));
    }
    match upcs.as_slice() {
        [] if !upc_id.is_empty() => r.add(
            Level::Warning,
            "UPC/EAN is only in DDPID, not in the PQ descriptor, so it may not reach the disc",
        ),
        [] => {}
        [u] => {
            if let Err(e) = codes::normalize_upc_ean(u) {
                r.add(Level::Error, format!("PQ UPC/EAN {u}: {e}"));
            } else if !upc_id.is_empty() && *u != upc_id {
                r.add(
                    Level::Error,
                    format!("UPC/EAN differs: DDPID {upc_id}, PQ {u}"),
                );
            } else {
                r.add(Level::Ok, format!("UPC/EAN {u}"));
            }
        }
        _ => r.add(
            Level::Error,
            format!(
                "PQ descriptor holds several UPC/EAN codes: {}",
                upcs.join(", ")
            ),
        ),
    }
    let mut last = 0;
    for (i, e) in img.pq.iter().enumerate() {
        if e.frame < last {
            r.add(
                Level::Error,
                format!(
                    "PQ entry {} at {} is earlier than the entry before it",
                    i + 1,
                    Msf::from_frames(e.frame)
                ),
            );
        }
        last = e.frame;
        if !e.isrc.is_empty()
            && let Err(err) = codes::normalize_isrc(&e.isrc)
        {
            r.add(Level::Error, format!("ISRC {}: {err}", e.isrc));
        }
    }
    if !img.pq.iter().any(|e| e.track.is_none()) {
        r.add(Level::Error, "PQ descriptor has no lead-out (AA) entry");
    }

    match img.disc() {
        Ok(disc) => {
            let end = img.image_start + img.image_sectors;
            if img.image_file.is_some() && disc.lead_out != end {
                r.add(
                    Level::Error,
                    format!(
                        "lead-out at {} but the audio data ends at {}",
                        Msf::from_frames(disc.lead_out),
                        Msf::from_frames(end)
                    ),
                );
            }
            let issues = validate::disc(&disc);
            for i in &issues {
                let level = match i.severity {
                    validate::Severity::Error => Level::Error,
                    validate::Severity::Warning => Level::Warning,
                    validate::Severity::Info => Level::Ok,
                };
                r.add(level, i.message.clone());
            }
            if issues
                .iter()
                .all(|i| i.severity != validate::Severity::Error)
            {
                let indexes: usize = disc.tracks.iter().map(|t| t.indexes.len()).sum();
                let isrcs = disc.tracks.iter().filter(|t| t.isrc.is_some()).count();
                r.add(
                    Level::Ok,
                    format!(
                        "PQ: {} tracks, {} subindexes, {} ISRCs, lead-out {}",
                        disc.tracks.len(),
                        indexes,
                        isrcs,
                        Msf::from_frames(disc.lead_out)
                    ),
                );
            }
            if let Some(ct) = &img.cdtext {
                if ct.bad_crc.is_empty() {
                    r.add(Level::Ok, "CD-Text: all pack CRCs correct");
                } else {
                    r.add(
                        Level::Error,
                        format!("CD-Text: {} packs with a wrong CRC", ct.bad_crc.len()),
                    );
                }
                let n = ct.text.tracks.len();
                if ct.text.first_track != 1 || n != disc.tracks.len() {
                    r.add(
                        Level::Warning,
                        format!(
                            "CD-Text covers tracks {}-{}, the disc has {} tracks",
                            ct.text.first_track,
                            ct.last_track,
                            disc.tracks.len()
                        ),
                    );
                }
                if !matches!(ct.charset, 0x00 | 0x01 | 0x80) {
                    r.add(
                        Level::Warning,
                        format!("CD-Text character set code 0x{:02X}", ct.charset),
                    );
                }
            }
        }
        Err(e) => r.add(Level::Error, e.to_string()),
    }

    verify_checksums(dir, &mut r, progress);
    (r, Some(img))
}

fn md5_file(
    path: &Path,
    done: &mut u64,
    total: u64,
    progress: &mut dyn FnMut(f32),
) -> std::io::Result<String> {
    let mut f = File::open(path)?;
    let mut h = Md5::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        *done += n as u64;
        progress(*done as f32 / total.max(1) as f32);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Reads md5sum-format lines (`<hash> *name` or `<hash>  name`) from any *.md5 file.
fn verify_checksums(dir: &Path, r: &mut Report, progress: &mut dyn FnMut(f32)) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut sums: Vec<(String, String, String)> = Vec::new();
    for e in entries.flatten() {
        let p = e.path();
        let is_md5 = p
            .extension()
            .and_then(|x| x.to_str())
            .is_some_and(|x| x.eq_ignore_ascii_case("md5"));
        if !is_md5 {
            continue;
        }
        let Ok(text) = fs::read_to_string(&p) else {
            continue;
        };
        let source = p.file_name().unwrap().to_string_lossy().to_string();
        for line in text.lines() {
            let line = line.trim();
            let Some((hash, rest)) = line.split_once(char::is_whitespace) else {
                continue;
            };
            if hash.len() != 32 || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
                continue;
            }
            let name = rest.trim_start().trim_start_matches('*').trim();
            sums.push((source.clone(), name.to_string(), hash.to_ascii_lowercase()));
        }
    }
    if sums.is_empty() {
        r.add(
            Level::Warning,
            "no MD5 checksum file found, integrity not verified",
        );
        return;
    }
    let paths: HashMap<&str, Option<std::path::PathBuf>> = sums
        .iter()
        .map(|(_, n, _)| (n.as_str(), find_file(dir, n)))
        .collect();
    let total: u64 = paths
        .values()
        .flatten()
        .map(|p| fs::metadata(p).map(|m| m.len()).unwrap_or(0))
        .sum();
    let mut done = 0;
    for (source, name, hash) in &sums {
        match &paths[name.as_str()] {
            None => r.add(Level::Error, format!("{source}: {name} is missing")),
            Some(p) => match md5_file(p, &mut done, total, progress) {
                Ok(h) if h == *hash => r.add(Level::Ok, format!("MD5 {name}: OK")),
                Ok(_) => r.add(Level::Error, format!("MD5 {name}: does not match {source}")),
                Err(e) => r.add(Level::Error, format!("{name}: {e}")),
            },
        }
    }
}
