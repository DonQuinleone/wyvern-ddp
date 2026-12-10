//! Project backup: the project file and every audio file it uses, in one folder.

use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use super::audio::{sanitize, unique_name};
use crate::error::IoContext;
use crate::project::{EXTENSION, Project, Source};
use crate::{Error, Result};

fn copy(from: &Path, to: &Path, progress: &mut dyn FnMut(u64) -> bool) -> Result<()> {
    let mut src = File::open(from).at(from)?;
    let mut dst = File::create(to).at(to)?;
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = src.read(&mut buf).at(from)?;
        if n == 0 {
            break;
        }
        dst.write_all(&buf[..n]).at(to)?;
        if !progress(n as u64) {
            return Err(Error::Cancelled);
        }
    }
    dst.flush().at(to)
}

/// Copies the sources' original files and the cover into `dir/Audio` and saves the project as
/// `dir/<project_name>.wyvern` pointing at the copies. `dir` must be empty or not exist yet.
pub fn backup_project(
    project: &Project,
    project_name: &str,
    dir: &Path,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<PathBuf> {
    if dir.exists() && fs::read_dir(dir).at(dir)?.next().is_some() {
        return Err(Error::Project(format!(
            "the backup folder {} is not empty",
            dir.display()
        )));
    }
    let audio = dir.join("Audio");
    fs::create_dir_all(&audio).at(&audio)?;

    let mut originals: Vec<PathBuf> = project
        .sources
        .iter()
        .flat_map(Source::files)
        .cloned()
        .collect();
    let disc_albums = project.tracks.iter().filter_map(|t| t.new_disc.as_ref());
    originals.extend(
        std::iter::once(&project.album)
            .chain(disc_albums)
            .filter_map(|a| a.cover.clone()),
    );
    let mut unique = Vec::new();
    let mut seen = HashSet::new();
    for p in originals {
        if seen.insert(p.clone()) {
            unique.push(p);
        }
    }
    let total: u64 = unique
        .iter()
        .map(|p| fs::metadata(p).map_or(0, |m| m.len()))
        .sum();

    let mut used = HashSet::new();
    let mut copies = HashMap::new();
    let mut done = 0u64;
    for from in unique {
        let name = from
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "audio".into());
        let to = audio.join(unique_name(&name, &mut used));
        copy(&from, &to, &mut |n| {
            done += n;
            progress(done as f32 / total.max(1) as f32)
        })?;
        copies.insert(from, to);
    }

    let mut backup = project.clone();
    for s in &mut backup.sources {
        s.path = copies[&s.path].clone();
        if let Some(r) = &mut s.right {
            *r = copies[&*r].clone();
        }
    }
    let disc_albums = backup.tracks.iter_mut().filter_map(|t| t.new_disc.as_mut());
    for a in std::iter::once(&mut backup.album).chain(disc_albums) {
        if let Some(c) = &mut a.cover {
            *c = copies[c].clone();
        }
    }
    let mut stem = sanitize(project_name);
    if stem.is_empty() {
        stem = "Project".into();
    }
    let path = dir.join(format!("{stem}.{EXTENSION}"));
    backup.save(&path)?;
    Ok(path)
}
