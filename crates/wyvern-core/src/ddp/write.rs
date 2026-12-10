use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use md5::{Digest, Md5};

use super::*;
use crate::disc::Disc;
use crate::error::IoContext;
use crate::msf::{BYTES_PER_SECTOR, FRAMES_PER_SECOND, SAMPLES_PER_FRAME};
use crate::{Error, Result, cdtext, validate};

/// Produces the program audio sequentially as interleaved 16-bit stereo samples.
pub trait SampleSource {
    fn read(&mut self, out: &mut [i16]) -> Result<()>;
}

#[derive(Debug, Clone)]
pub struct WriteOptions {
    pub checksum_file: String,
    /// Up to 48 ASCII characters naming the master; not transferred to the disc.
    pub master_id: String,
    /// Repeat the UPC/EAN on every PQ entry rather than only the first.
    pub upc_on_every_entry: bool,
    /// Allow writing into a folder that already holds DDP files.
    pub overwrite: bool,
}

impl Default for WriteOptions {
    fn default() -> Self {
        Self {
            checksum_file: DEFAULT_CHECKSUM_FILE.into(),
            master_id: String::new(),
            upc_on_every_entry: true,
            overwrite: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Written {
    pub dir: PathBuf,
    /// (file name, size in bytes, MD5 hex) for every DDP file.
    pub files: Vec<(String, u64, String)>,
}

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

/// Builds the PQ descriptor for a disc.
pub fn pq_descriptor(disc: &Disc, upc_on_every_entry: bool) -> Vec<u8> {
    let upc = disc.upc.as_deref().unwrap_or("");
    let mut out = Vec::new();
    let mut entry = |track: &str, index: u8, frame: u32, control: u8, isrc: &str, first: bool| {
        let mut r = Record::blank(&PQ_FIELDS);
        r.set("SPV", "VVVS");
        r.set("TRK", track);
        r.set_num("IDX", index as u64);
        r.set_num("MIN", (frame / (60 * FRAMES_PER_SECOND)) as u64);
        r.set_num("SEC", ((frame / FRAMES_PER_SECOND) % 60) as u64);
        r.set_num("FRM", (frame % FRAMES_PER_SECOND) as u64);
        r.set("CTRL1", &format!("{control:02X}"));
        r.set("ISRC", isrc);
        if first || upc_on_every_entry {
            r.set("UPC", upc);
        }
        out.extend_from_slice(r.as_bytes());
    };

    entry("00", 0, 0, 0x01, "", true);
    for (i, t) in disc.tracks.iter().enumerate() {
        let n = format!("{:02}", i + 1);
        let isrc = t.isrc.as_deref().unwrap_or("");
        let c = t.control_byte();
        let pregap = if i == 0 {
            Some(0)
        } else {
            t.pregap.filter(|p| *p < t.start)
        };
        if let Some(p) = pregap {
            entry(&n, 0, p, c, isrc, false);
        }
        entry(
            &n,
            1,
            t.start,
            c,
            if pregap.is_some() { "" } else { isrc },
            false,
        );
        for (k, x) in t.indexes.iter().enumerate() {
            entry(&n, (k + 2) as u8, *x, c, "", false);
        }
    }
    // The lead-out entry is written twice, as other mastering tools do.
    entry("AA", 1, disc.lead_out, 0x01, "", false);
    entry("AA", 1, disc.lead_out, 0x01, "", false);
    out
}

fn map_packet(dst: &str, len: u64, sub: &str, file: &str) -> Record {
    let mut r = Record::blank(&MS_FIELDS);
    r.set("MPV", "VVVM");
    r.set("DST", dst);
    r.set_num("DSL", len);
    r.set("SUB", sub);
    r.set_num("SIZ", 17);
    r.set("DSI", file);
    r
}

/// Writes a DDP 2.00 fileset for `disc` into `dir`, streaming the audio from `source`.
/// `progress` receives the fraction done and returns `false` to cancel.
pub fn write(
    dir: &Path,
    disc: &Disc,
    source: &mut dyn SampleSource,
    opts: &WriteOptions,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<Written> {
    let errors: Vec<_> = validate::disc(disc)
        .into_iter()
        .filter(|i| i.severity == validate::Severity::Error)
        .map(|i| i.message)
        .collect();
    if !errors.is_empty() {
        return Err(Error::Invalid(errors.join("; ")));
    }
    if !opts.master_id.is_ascii() || opts.master_id.len() > 48 {
        return Err(Error::Ddp(
            "master ID must be at most 48 ASCII characters".into(),
        ));
    }
    let cdtext = match &disc.cdtext {
        Some(t) => cdtext::encode(t)?,
        None => Vec::new(),
    };

    fs::create_dir_all(dir).at(dir)?;
    if !opts.overwrite {
        for f in [DDPID_FILE, DDPMS_FILE, PQ_FILE, IMAGE_FILE, CDTEXT_FILE] {
            if dir.join(f).exists() {
                return Err(Error::Ddp(format!(
                    "{} already contains a DDP fileset",
                    dir.display()
                )));
            }
        }
    }

    let mut files = Vec::new();
    let mut put = |name: &str, data: &[u8]| -> Result<()> {
        let path = dir.join(name);
        fs::write(&path, data).at(&path)?;
        files.push((name.to_string(), data.len() as u64, hex(&Md5::digest(data))));
        Ok(())
    };

    // Program audio first: it is by far the longest step.
    let image_path = dir.join(IMAGE_FILE);
    let result = write_image(&image_path, disc.lead_out, source, progress);
    let (image_len, image_md5) = match result {
        Ok(v) => v,
        Err(e) => {
            let _ = fs::remove_file(&image_path);
            return Err(e);
        }
    };

    let pq = pq_descriptor(disc, opts.upc_on_every_entry);
    let mut ms = Vec::new();
    if !cdtext.is_empty() {
        ms.extend_from_slice(
            map_packet("S0", cdtext.len() as u64, "CDTEXT", CDTEXT_FILE).as_bytes(),
        );
    }
    ms.extend_from_slice(map_packet("S0", pq.len() as u64, "PQ DESCR", PQ_FILE).as_bytes());
    let mut image = map_packet("D0", disc.lead_out as u64, "", IMAGE_FILE);
    image.set_num("DSS", 0);
    image.set("CDM", "DA");
    image.set("SSM", "7");
    image.set("SCR", "0");
    image.set_num_right("PRE2", crate::msf::FIRST_PREGAP as u64);
    ms.extend_from_slice(image.as_bytes());

    let mut id = Record::blank(&ID_FIELDS);
    id.set("DDPID", "DDP 2.00");
    id.set("UPC", disc.upc.as_deref().unwrap_or(""));
    id.set("MID", &opts.master_id);
    id.set("TYPE", "CD");

    put(DDPID_FILE, id.as_bytes())?;
    put(DDPMS_FILE, &ms)?;
    put(PQ_FILE, &pq)?;
    if !cdtext.is_empty() {
        put(CDTEXT_FILE, &cdtext)?;
    } else if opts.overwrite {
        let _ = fs::remove_file(dir.join(CDTEXT_FILE));
    }
    files.push((IMAGE_FILE.to_string(), image_len, image_md5));

    let order = [DDPID_FILE, DDPMS_FILE, PQ_FILE, IMAGE_FILE, CDTEXT_FILE];
    files.sort_by_key(|f| order.iter().position(|o| *o == f.0));
    let sums: String = files
        .iter()
        .map(|(n, _, h)| format!("{h} *{n}\n"))
        .collect();
    let sum_path = dir.join(&opts.checksum_file);
    fs::write(&sum_path, sums).at(&sum_path)?;

    Ok(Written {
        dir: dir.to_path_buf(),
        files,
    })
}

fn write_image(
    path: &Path,
    sectors: u32,
    source: &mut dyn SampleSource,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<(u64, String)> {
    let mut out = BufWriter::with_capacity(1 << 20, File::create(path).at(path)?);
    let mut md5 = Md5::new();
    // One second of audio per step.
    let step = FRAMES_PER_SECOND;
    let mut samples = vec![0i16; (step as u64 * SAMPLES_PER_FRAME * 2) as usize];
    let mut bytes = Vec::with_capacity(samples.len() * 2);
    let mut done = 0u32;
    while done < sectors {
        let n = step.min(sectors - done);
        let buf = &mut samples[..(n as u64 * SAMPLES_PER_FRAME * 2) as usize];
        source.read(buf)?;
        bytes.clear();
        for s in buf.iter() {
            bytes.extend_from_slice(&s.to_le_bytes());
        }
        md5.update(&bytes);
        out.write_all(&bytes).at(path)?;
        done += n;
        if !progress(done as f32 / sectors as f32) {
            return Err(Error::Cancelled);
        }
    }
    out.flush().at(path)?;
    Ok((sectors as u64 * BYTES_PER_SECTOR, hex(&md5.finalize())))
}
