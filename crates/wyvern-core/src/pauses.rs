//! Turning pauses found in the mix into CD tracks.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::audio::analysis::Pause;
use crate::msf::{FIRST_PREGAP, SAMPLE_RATE, frames_to_samples};
use crate::project::{Project, Track, frame_ceil, frame_of};
use crate::{Error, Result};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PauseOptions {
    /// A pause that would leave a track shorter than this many samples is ignored...
    pub min_track: u64,
    /// ...unless the pause itself lasts longer than this many samples.
    pub keep_longer_than: u64,
    /// The pause becomes the new track's index 00 and index 01 sits where the audio returns.
    /// Otherwise index 01 sits the project's `before_track` frames before the audio.
    pub pregap_markers: bool,
    /// Replace the track list instead of adding tracks to it.
    pub replace: bool,
    /// When replacing, track N keeps the CD-Text, ISRC and flags of the old track N.
    pub keep_metadata: bool,
}

impl Default for PauseOptions {
    fn default() -> Self {
        let s = SAMPLE_RATE as u64;
        Self {
            min_track: 30 * s,
            keep_longer_than: 5 * s,
            pregap_markers: true,
            replace: false,
            keep_metadata: true,
        }
    }
}

fn audio_start(project: &Project) -> u64 {
    project
        .audible_clips()
        .map(|c| c.position)
        .min()
        .unwrap_or(0)
}

/// Indexes of the pauses that start a track. Silence before the first audio never does, nor
/// in add mode a pause before track 1 or one that already holds a track start.
pub fn select(project: &Project, pauses: &[Pause], opts: &PauseOptions) -> Vec<usize> {
    let (first, last) = (audio_start(project), project.audio_end());
    let fixed: Vec<u64> = if opts.replace {
        vec![first]
    } else {
        project
            .tracks
            .iter()
            .map(|t| frames_to_samples(t.start))
            .collect()
    };
    let Some(&earliest) = fixed.first() else {
        return Vec::new();
    };
    let mut kept = Vec::new();
    let mut prev_end = 0;
    for (i, p) in pauses.iter().enumerate() {
        if p.end <= first.max(earliest) || fixed.iter().any(|f| (p.start..=p.end).contains(f)) {
            continue;
        }
        let before = fixed
            .iter()
            .copied()
            .filter(|f| *f <= p.start)
            .chain([prev_end])
            .max()
            .unwrap_or(0);
        let after = fixed.iter().copied().find(|f| *f >= p.end).unwrap_or(last);
        let long = p.end - p.start > opts.keep_longer_than;
        let fits =
            p.start - before >= opts.min_track && after.saturating_sub(p.end) >= opts.min_track;
        if long || fits {
            kept.push(i);
            prev_end = p.end;
        }
    }
    kept
}

/// Where a pause puts the next track: its index 00, if any, and index 01, in frames.
fn place(p: &Pause, before_track: u32, pregap_markers: bool) -> (Option<u32>, u32) {
    let quiet = frame_ceil(p.start);
    let sound = frame_of(p.end);
    if pregap_markers {
        (Some(quiet).filter(|q| *q < sound), sound)
    } else {
        (None, sound.saturating_sub(before_track).max(quiet))
    }
}

/// Adds a track at each selected pause, or replaces the track list with one track for the
/// audio before the first pause and one after each. Returns the number of tracks made.
pub fn apply(project: &mut Project, pauses: &[Pause], opts: &PauseOptions) -> Result<usize> {
    if opts.replace && project.disc_count() > 1 {
        return Err(Error::Project(
            "the track list of a project with several CDs cannot be replaced".into(),
        ));
    }
    let before = project.settings.before_track;
    let marks: Vec<(Option<u32>, u32)> = select(project, pauses, opts)
        .into_iter()
        .map(|i| place(&pauses[i], before, opts.pregap_markers))
        .collect();
    if opts.replace {
        replace(project, &marks, opts.keep_metadata);
        return Ok(project.tracks.len());
    }
    let mut added = HashSet::new();
    for (pregap, start) in marks {
        if project.tracks.first().is_none_or(|t| start <= t.start) {
            continue;
        }
        let id = project.new_id();
        project.tracks.push(Track {
            id,
            pregap,
            start,
            ..Default::default()
        });
        added.insert(id);
    }
    project.sort_tracks();
    for i in 1..project.tracks.len() {
        if !added.contains(&project.tracks[i].id) {
            continue;
        }
        let (head, tail) = project.tracks.split_at_mut(i);
        let (prev, new) = (&mut head[i - 1], &mut tail[0]);
        let moved: Vec<u32> = prev.indexes.extract_if(.., |x| *x >= new.start).collect();
        new.indexes = moved.into_iter().filter(|x| *x > new.start).collect();
        // A pause cannot reach back over the previous track's own markers.
        let last = prev
            .indexes
            .iter()
            .copied()
            .max()
            .unwrap_or(0)
            .max(prev.start);
        new.pregap = new.pregap.filter(|p| *p > last);
    }
    Ok(added.len())
}

fn replace(project: &mut Project, marks: &[(Option<u32>, u32)], keep_metadata: bool) {
    let old = std::mem::take(&mut project.tracks);
    let first = old.first().map_or_else(
        || {
            frame_of(audio_start(project))
                .saturating_sub(project.settings.before_first_track)
                .max(FIRST_PREGAP)
        },
        |t| t.start,
    );
    let starts = std::iter::once((old.first().and_then(|t| t.pregap), first))
        .chain(marks.iter().copied().filter(|(_, s)| *s > first));
    let mut tracks = Vec::new();
    for (i, (pregap, start)) in starts.enumerate() {
        let id = old.get(i).map_or_else(|| project.new_id(), |t| t.id);
        let mut t = Track {
            id,
            pregap,
            start,
            hidden_audio: i == 0 && old.first().is_some_and(|t| t.hidden_audio),
            ..Default::default()
        };
        if let Some(o) = old.get(i).filter(|_| keep_metadata) {
            t.text = o.text.clone();
            t.isrc = o.isrc.clone();
            t.copy_permitted = o.copy_permitted;
            t.pre_emphasis = o.pre_emphasis;
        }
        tracks.push(t);
    }
    project.tracks = tracks;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Clip;

    const S: u64 = SAMPLE_RATE as u64;

    /// One clip from 2 s to 200 s, with tracks at the given seconds.
    fn project(tracks: &[u64]) -> Project {
        let mut p = Project::default();
        p.clips.push(Clip {
            id: 5,
            source: 1,
            lane: 1,
            name: "Example".into(),
            position: 2 * S,
            offset: 0,
            length: 198 * S,
            gain_db: 0.0,
            fade_in: Default::default(),
            fade_out: Default::default(),
            muted: false,
        });
        p.next_id = 100;
        p.end = 200 * 75 + 60;
        for (i, &s) in tracks.iter().enumerate() {
            p.tracks.push(Track {
                id: 10 + i as u64,
                start: (s * 75) as u32,
                ..Default::default()
            });
        }
        p
    }

    fn pause(from: f64, to: f64) -> Pause {
        Pause {
            start: (from * S as f64) as u64,
            end: (to * S as f64) as u64,
        }
    }

    #[test]
    fn short_tracks_are_ignored_unless_the_pause_is_long() {
        let p = project(&[2]);
        let pauses = [
            pause(0.0, 2.0),
            pause(40.0, 42.0),
            pause(50.0, 52.0),
            pause(56.0, 62.5),
            pause(120.0, 121.5),
            pause(195.0, 196.0),
        ];
        let opts = PauseOptions::default();
        // The leading silence, a track of 8 s, and a last track of 4 s are dropped; the
        // 6.5 s pause counts although its track is only 14 s.
        assert_eq!(select(&p, &pauses, &opts), [1, 3, 4]);
        let all = PauseOptions {
            min_track: 0,
            ..opts.clone()
        };
        assert_eq!(select(&p, &pauses, &all), [1, 2, 3, 4, 5]);
        let none = PauseOptions {
            keep_longer_than: u64::MAX,
            min_track: 300 * S,
            ..opts
        };
        assert!(select(&p, &pauses, &none).is_empty());
    }

    #[test]
    fn existing_tracks_bound_the_lengths_in_add_mode() {
        // A track already starts at 60 s, so a pause at 45 s leaves 13 s after it and is dropped,
        // and the pause holding the 60 s start adds nothing.
        let p = project(&[2, 60]);
        let pauses = [pause(45.0, 47.0), pause(59.0, 61.0), pause(100.0, 101.0)];
        assert_eq!(select(&p, &pauses, &PauseOptions::default()), [2]);
        let replace = PauseOptions {
            replace: true,
            ..Default::default()
        };
        assert_eq!(select(&p, &pauses, &replace), [0, 2]);
    }

    #[test]
    fn added_tracks_get_a_pause_or_sit_before_the_audio() {
        let mut p = project(&[2]);
        p.tracks[0].indexes = vec![150 * 75, 160 * 75];
        let pauses = [pause(100.0, 103.0)];
        let n = apply(&mut p, &pauses, &PauseOptions::default()).unwrap();
        assert_eq!(n, 1);
        let t = &p.tracks[1];
        assert_eq!((t.pregap, t.start), (Some(100 * 75), 103 * 75));
        // Indexes after the new track's start move to it.
        assert!(p.tracks[0].indexes.is_empty());
        assert_eq!(t.indexes, [150 * 75, 160 * 75]);

        let mut p = project(&[2]);
        let opts = PauseOptions {
            pregap_markers: false,
            ..Default::default()
        };
        apply(&mut p, &pauses, &opts).unwrap();
        let t = &p.tracks[1];
        assert_eq!((t.pregap, t.start), (None, 103 * 75 - 15));
    }

    #[test]
    fn replacing_keeps_metadata_in_order() {
        let mut p = project(&[2, 90]);
        p.tracks[0].pregap = Some(0);
        p.tracks[0].text.title = "One".into();
        p.tracks[1].text.title = "Two".into();
        p.tracks[1].isrc = "GBXYZ2600002".into();
        p.tracks[1].copy_permitted = true;
        p.tracks[1].indexes = vec![95 * 75];
        let pauses = [pause(50.0, 52.0), pause(120.0, 122.0)];
        let opts = PauseOptions {
            replace: true,
            ..Default::default()
        };
        let mut q = p.clone();
        assert_eq!(apply(&mut q, &pauses, &opts).unwrap(), 3);
        let titles: Vec<&str> = q.tracks.iter().map(|t| t.text.title.as_str()).collect();
        assert_eq!(titles, ["One", "Two", ""]);
        let starts: Vec<u32> = q.tracks.iter().map(|t| t.start).collect();
        assert_eq!(starts, [150, 52 * 75, 122 * 75]);
        assert_eq!(q.tracks[0].pregap, Some(0));
        assert_eq!(q.tracks[1].isrc, "GBXYZ2600002");
        assert!(q.tracks[1].copy_permitted && q.tracks[1].indexes.is_empty());
        assert_eq!(
            (q.tracks[0].id, q.tracks[1].id, q.tracks[2].id),
            (10, 11, 100)
        );

        let blank = PauseOptions {
            keep_metadata: false,
            ..opts.clone()
        };
        let mut q = p.clone();
        apply(&mut q, &pauses, &blank).unwrap();
        assert!(
            q.tracks
                .iter()
                .all(|t| t.text.title.is_empty() && t.isrc.is_empty())
        );

        p.start_disc_at(1);
        assert!(apply(&mut p, &pauses, &opts).is_err());
    }
}
