//! Zipping a DDP folder for delivery.

use std::fs::{self, File};
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use ::zip::write::SimpleFileOptions;
use ::zip::{CompressionMethod, DateTime, ZipWriter};
use chrono::{Datelike, Timelike};

use crate::error::IoContext;
use crate::{Error, Result};

/// Files above this size are stored: audio does not deflate usefully.
const STORE_ABOVE: u64 = 1 << 20;

fn files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .at(dir)?
        .map(|e| e.map(|e| e.path()))
        .collect::<std::io::Result<_>>()
        .at(dir)?;
    entries.sort();
    for p in entries {
        if p.is_dir() {
            files(&p, out)?;
        } else {
            out.push(p);
        }
    }
    Ok(())
}

fn modified(path: &Path) -> Option<DateTime> {
    let t: chrono::DateTime<chrono::Local> = fs::metadata(path).ok()?.modified().ok()?.into();
    DateTime::from_date_and_time(
        t.year().try_into().ok()?,
        t.month() as u8,
        t.day() as u8,
        t.hour() as u8,
        t.minute() as u8,
        t.second() as u8,
    )
    .ok()
}

/// Zips every file under `dir` into `zip_path`, inside a top-level folder named like `dir`.
pub fn zip_folder(
    dir: &Path,
    zip_path: &Path,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<()> {
    let root = dir
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .ok_or_else(|| Error::Project(format!("{} has no folder name", dir.display())))?;
    let mut list = Vec::new();
    files(dir, &mut list)?;
    let total: u64 = list
        .iter()
        .map(|p| fs::metadata(p).map_or(0, |m| m.len()))
        .sum();

    let mut tmp = zip_path.as_os_str().to_owned();
    tmp.push(".partial");
    let tmp = PathBuf::from(tmp);
    let result = (|| {
        let zip_err = |e: ::zip::result::ZipError| Error::Io {
            path: zip_path.to_path_buf(),
            source: std::io::Error::other(e),
        };
        let mut zip = ZipWriter::new(BufWriter::new(File::create(&tmp).at(&tmp)?));
        let mut done = 0u64;
        let mut buf = vec![0u8; 1 << 20];
        for path in &list {
            let rel = path.strip_prefix(dir).unwrap_or(path);
            let name = std::iter::once(root.clone())
                .chain(
                    rel.components()
                        .map(|c| c.as_os_str().to_string_lossy().to_string()),
                )
                .collect::<Vec<_>>()
                .join("/");
            let len = fs::metadata(path).at(path)?.len();
            let method = if len > STORE_ABOVE {
                CompressionMethod::Stored
            } else {
                CompressionMethod::Deflated
            };
            let mut options = SimpleFileOptions::default()
                .compression_method(method)
                .large_file(len >= u32::MAX as u64);
            if let Some(t) = modified(path) {
                options = options.last_modified_time(t);
            }
            zip.start_file(name, options).map_err(zip_err)?;
            let mut f = File::open(path).at(path)?;
            loop {
                let n = f.read(&mut buf).at(path)?;
                if n == 0 {
                    break;
                }
                zip.write_all(&buf[..n]).at(&tmp)?;
                done += n as u64;
                if !progress(done as f32 / total.max(1) as f32) {
                    return Err(Error::Cancelled);
                }
            }
        }
        zip.finish().map_err(zip_err)?.flush().at(&tmp)
    })();
    match result {
        Ok(()) => fs::rename(&tmp, zip_path).at(zip_path),
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            Err(e)
        }
    }
}
