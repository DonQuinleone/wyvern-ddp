//! Bringing audio, DDP images and cue sheets into a project.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::audio::analysis::first_audio;
use crate::audio::{self, convert};
use crate::cdtext::TextFields;
use crate::msf::{FIRST_PREGAP, SAMPLE_RATE, frames_to_samples};
use crate::project::{ChannelMap, Clip, Lane, Project, Source, Track, frame_ceil};
use crate::{Error, Result, ddp};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportOptions {
    /// Pause inserted between consecutive files, in frames.
    pub pause_frames: u32,
    /// Track 1 index 01 sits this many frames before its audio.
    pub before_first_track: u32,
    /// Other tracks' index 01 sits this many frames before their audio.
    pub before_track: u32,
    /// A track's end (the next pregap) sits this many frames after its audio.
    pub after_track: u32,
    /// The CD end sits this many frames after the last audio.
    pub after_last_track: u32,
    pub titles_from_filenames: bool,
    pub remove_leading_numbers: bool,
    pub underscores_to_spaces: bool,
    pub title_case: bool,
    pub mono: ChannelMap,
    pub new_lane_per_file: bool,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self {
            pause_frames: 150,
            before_first_track: 32,
            before_track: 15,
            after_track: 3,
            after_last_track: 60,
            titles_from_filenames: true,
            remove_leading_numbers: true,
            underscores_to_spaces: true,
            title_case: false,
            mono: ChannelMap::Both,
            new_lane_per_file: false,
        }
    }
}

/// Track title derived from a file name according to the options.
pub fn title_from_filename(path: &Path, opts: &ImportOptions) -> String {
    let mut t = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    if opts.underscores_to_spaces {
        t = t.replace('_', " ");
    }
    if opts.remove_leading_numbers {
        let rest = t.trim_start_matches(|c: char| c.is_ascii_digit());
        if rest.len() != t.len() {
            let rest = rest
                .trim_start_matches([' ', '-', '.', '_', ')'])
                .trim_start();
            if !rest.is_empty() {
                t = rest.to_string();
            }
        }
    }
    if opts.title_case {
        t = t
            .split(' ')
            .map(|w| {
                let mut c = w.chars();
                c.next().map_or(String::new(), |f| {
                    f.to_uppercase()
                        .chain(c.flat_map(char::to_lowercase))
                        .collect()
                })
            })
            .collect::<Vec<_>>()
            .join(" ");
    }
    t.trim().to_string()
}

/// Prepares a source: reads its format and converts it to 44.1 kHz in `cache_dir` if needed.
pub fn load_source(
    project: &mut Project,
    path: &Path,
    map: ChannelMap,
    cache_dir: &Path,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<u64> {
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let (info, layout) = audio::probe(&path)?;
    let needs = audio::needs_conversion(&info, layout.as_ref());
    let (converted, length) = if needs {
        let dest = convert::cache_path(cache_dir, &path)?;
        let frames = match dest
            .exists()
            .then(|| crate::audio::pcm::probe(&dest))
            .and_then(|r| r.ok().flatten())
        {
            Some(l) => l.frames,
            None => convert::convert(&path, layout.as_ref(), map, &dest, progress)?,
        };
        (Some(dest), frames)
    } else {
        (None, info.frames)
    };
    if length == 0 {
        return Err(Error::Audio {
            path,
            reason: "the file holds no audio".into(),
        });
    }
    let id = project.new_id();
    project.sources.push(Source {
        id,
        path,
        info,
        converted,
        length,
        channel_map: map,
        raw_offset: None,
    });
    Ok(id)
}

/// Converts again any source whose 44.1 kHz copy is missing, as after opening a project that
/// was moved to another machine.
pub fn ensure_converted(
    project: &mut Project,
    cache_dir: &Path,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<()> {
    let total = project.sources.len().max(1) as f32;
    for (i, s) in project.sources.iter_mut().enumerate() {
        if s.converted.is_some() || s.raw_offset.is_some() {
            continue;
        }
        let (info, layout) = audio::probe(&s.path)?;
        if !audio::needs_conversion(&info, layout.as_ref()) {
            continue;
        }
        let dest = convert::cache_path(cache_dir, &s.path)?;
        if !dest.exists() {
            convert::convert(&s.path, layout.as_ref(), s.channel_map, &dest, &mut |f| {
                progress((i as f32 + f) / total)
            })?;
        }
        s.converted = Some(dest);
    }
    Ok(())
}

/// Appends audio files to the end of a project, one track per file, with HOFA-style marker
/// spacing. Returns the new clip ids.
pub fn import_audio(
    project: &mut Project,
    paths: &[PathBuf],
    opts: &ImportOptions,
    cache_dir: &Path,
    progress: &mut dyn FnMut(usize, f32) -> bool,
) -> Result<Vec<u64>> {
    let mut clips = Vec::new();
    for (n, path) in paths.iter().enumerate() {
        let source = load_source(project, path, opts.mono, cache_dir, &mut |f| progress(n, f))?;
        let length = project.source(source).unwrap().length;
        let lane = if opts.new_lane_per_file && !project.clips.is_empty() {
            let id = project.new_id();
            project.lanes.push(Lane {
                id,
                name: (project.lanes.len() + 1).to_string(),
                muted: false,
            });
            id
        } else {
            project.lanes[0].id
        };
        let first = project.tracks.is_empty();
        let previous_end = project.clips.iter().map(Clip::end).max();
        let clip_frame = match previous_end {
            None => FIRST_PREGAP + opts.before_first_track,
            Some(e) => frame_ceil(e) + opts.pause_frames,
        };
        let position = frames_to_samples(clip_frame);
        let start = if first {
            clip_frame - opts.before_first_track
        } else {
            clip_frame.saturating_sub(opts.before_track)
        };
        let pregap = previous_end
            .map(|e| frame_ceil(e) + opts.after_track)
            .filter(|p| *p < start && !first);
        let id = project.new_id();
        let name = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        project.clips.push(Clip {
            id,
            source,
            lane,
            name,
            position,
            offset: 0,
            length,
            gain_db: 0.0,
            fade_in: Default::default(),
            fade_out: Default::default(),
            muted: false,
        });
        let tid = project.new_id();
        project.tracks.push(Track {
            id: tid,
            pregap,
            start,
            text: TextFields {
                title: if opts.titles_from_filenames {
                    title_from_filename(path, opts)
                } else {
                    String::new()
                },
                ..Default::default()
            },
            ..Default::default()
        });
        project.end = frame_ceil(position + length) + opts.after_last_track;
        clips.push(id);
    }
    project.sort_tracks();
    Ok(clips)
}

/// Opens a DDP image as a new project whose single clip plays IMAGE.DAT.
pub fn project_from_ddp(dir: &Path) -> Result<Project> {
    let img = ddp::read(dir)?;
    let disc = img.disc()?;
    let image = img
        .image_file
        .clone()
        .ok_or_else(|| Error::Ddp("no audio data stream".into()))?;
    let mut p = Project::default();
    let sid = p.new_id();
    let length = img.image_sectors as u64 * crate::msf::SAMPLES_PER_FRAME;
    p.sources.push(Source {
        id: sid,
        path: image.clone(),
        info: crate::project::SourceInfo {
            format: "DDP".into(),
            sample_rate: SAMPLE_RATE,
            channels: 2,
            bits: 16,
            float: false,
            frames: length,
        },
        converted: None,
        length,
        channel_map: ChannelMap::Both,
        raw_offset: Some(img.image_offset),
    });
    let cid = p.new_id();
    p.clips.push(Clip {
        id: cid,
        source: sid,
        lane: p.lanes[0].id,
        name: "IMAGE.DAT".into(),
        position: frames_to_samples(img.image_start),
        offset: 0,
        length,
        gain_db: 0.0,
        fade_in: Default::default(),
        fade_out: Default::default(),
        muted: false,
    });
    let text = disc.cdtext.clone();
    for (i, t) in disc.tracks.iter().enumerate() {
        let id = p.new_id();
        p.tracks.push(Track {
            id,
            pregap: t.pregap,
            start: t.start,
            indexes: t.indexes.clone(),
            text: text
                .as_ref()
                .and_then(|c| c.tracks.get(i).cloned())
                .unwrap_or_default(),
            isrc: t.isrc.clone().unwrap_or_default(),
            copy_permitted: t.copy_permitted,
            pre_emphasis: t.pre_emphasis,
            ..Default::default()
        });
    }
    // Audio after the unreadable first two seconds but before track 1 is a hidden track.
    if let Some(t) = p.tracks.first()
        && t.start > FIRST_PREGAP
    {
        let from = frames_to_samples(FIRST_PREGAP);
        let hidden = first_audio(&p, from, frames_to_samples(t.start))?.is_some();
        p.tracks[0].hidden_audio = hidden;
    }
    p.end = disc.lead_out;
    p.album.upc = disc.upc.unwrap_or_default();
    p.album.master_id = img.id.get("MID");
    if let Some(c) = text {
        p.album.text = c.album;
        p.album.genre = c.genre;
        p.album.language = c.language;
        p.album.charset = c.charset;
    }
    Ok(p)
}
