//! Red Book and metadata rules, reported as issues rather than failures so the editor can
//! show them live.

use serde::Serialize;

use crate::disc::Disc;
use crate::msf::{FIRST_PREGAP, FRAMES_PER_SECOND, Msf};
use crate::project::Project;
use crate::{cdtext, codes};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Issue {
    pub severity: Severity,
    /// Stable identifier for the rule.
    pub code: &'static str,
    pub message: String,
    /// 1-based track number the issue concerns.
    pub track: Option<usize>,
}

fn issue(severity: Severity, code: &'static str, track: Option<usize>, message: String) -> Issue {
    Issue {
        severity,
        code,
        message,
        track,
    }
}

pub const MIN_TRACK_FRAMES: u32 = 4 * FRAMES_PER_SECOND;
/// 79:57:74, the longest program that fits the Red Book's 80-minute disc.
pub const RED_BOOK_MAX_FRAMES: u32 = 80 * 60 * FRAMES_PER_SECOND - 1;
/// 99:59:74, the largest time the subcode can express.
pub const ABSOLUTE_MAX_FRAMES: u32 = 100 * 60 * FRAMES_PER_SECOND - 1;

use Severity::{Error, Warning};

/// Rules for the disc layout and codes.
pub fn disc(d: &Disc) -> Vec<Issue> {
    let mut out = Vec::new();
    let n = d.tracks.len();
    if n == 0 {
        out.push(issue(
            Error,
            "no-tracks",
            None,
            "the disc has no tracks".into(),
        ));
    }
    if n > 99 {
        out.push(issue(
            Error,
            "too-many-tracks",
            None,
            format!("{n} tracks, at most 99 are allowed"),
        ));
    }
    if let Some(t) = d.tracks.first()
        && t.start < FIRST_PREGAP
    {
        out.push(issue(
            Error,
            "first-pregap",
            Some(1),
            format!(
                "track 1 starts at {}, it must start at 00:02:00 or later",
                Msf::from_frames(t.start)
            ),
        ));
    }
    let mut previous_end = 0;
    for (i, t) in d.tracks.iter().enumerate() {
        let no = i + 1;
        if let Some(p) = t.pregap
            && p > t.start
        {
            out.push(issue(
                Error,
                "pregap-order",
                Some(no),
                format!("track {no}: pregap starts after index 01"),
            ));
        }
        if t.first() < previous_end {
            out.push(issue(
                Error,
                "track-order",
                Some(no),
                format!("track {no} starts before the previous track"),
            ));
        }
        let mut last = t.start;
        for (k, x) in t.indexes.iter().enumerate() {
            if *x <= last {
                out.push(issue(
                    Error,
                    "index-order",
                    Some(no),
                    format!(
                        "track {no}: index {:02} is not after index {:02}",
                        k + 2,
                        k + 1
                    ),
                ));
            }
            last = *x;
        }
        if t.indexes.len() > 98 {
            out.push(issue(
                Error,
                "too-many-indexes",
                Some(no),
                format!("track {no}: more than 99 indexes"),
            ));
        }
        let end = d.track_end(i);
        if last >= end {
            out.push(issue(
                Error,
                "index-beyond-track",
                Some(no),
                format!("track {no}: an index lies beyond the end of the track"),
            ));
        }
        if end > t.start && end - t.start < MIN_TRACK_FRAMES {
            out.push(issue(
                Error,
                "track-too-short",
                Some(no),
                format!(
                    "track {no} is {} long, the minimum is 4 seconds",
                    Msf::from_frames(end - t.start)
                ),
            ));
        }
        if let Some(isrc) = &t.isrc
            && let Err(e) = codes::normalize_isrc(isrc)
        {
            out.push(issue(Error, "isrc", Some(no), format!("track {no}: {e}")));
        }
        previous_end = end;
    }
    let mut isrcs: Vec<(&str, usize)> = d
        .tracks
        .iter()
        .enumerate()
        .filter_map(|(i, t)| t.isrc.as_deref().map(|s| (s, i + 1)))
        .collect();
    isrcs.sort();
    for w in isrcs.windows(2) {
        if w[0].0 == w[1].0 {
            out.push(issue(
                Warning,
                "isrc-duplicate",
                Some(w[1].1),
                format!("tracks {} and {} share ISRC {}", w[0].1, w[1].1, w[0].0),
            ));
        }
    }
    if d.lead_out > ABSOLUTE_MAX_FRAMES {
        out.push(issue(
            Error,
            "too-long",
            None,
            format!(
                "the disc is {}, longer than the subcode can express",
                Msf::from_frames(d.lead_out)
            ),
        ));
    } else if d.lead_out > RED_BOOK_MAX_FRAMES {
        out.push(issue(
            Warning,
            "overlength",
            None,
            format!(
                "the disc is {}, longer than 79:57:74 needs overlength media",
                Msf::from_frames(d.lead_out)
            ),
        ));
    }
    if let Some(upc) = &d.upc
        && let Err(e) = codes::normalize_upc_ean(upc)
    {
        out.push(issue(Error, "upc", None, e));
    }
    if let Some(t) = &d.cdtext {
        if let Err(e) = cdtext::encode(t) {
            out.push(issue(Error, "cdtext", None, e.to_string()));
        } else if t.tracks.len() != n {
            out.push(issue(
                Error,
                "cdtext-tracks",
                None,
                "CD-Text track count differs from the disc".into(),
            ));
        } else {
            let missing: Vec<String> = t
                .tracks
                .iter()
                .enumerate()
                .filter(|(_, f)| f.title.is_empty())
                .map(|(i, _)| (i + 1).to_string())
                .collect();
            if t.album.title.is_empty() {
                out.push(issue(
                    Warning,
                    "cdtext-album-title",
                    None,
                    "CD-Text has no album title".into(),
                ));
            }
            if !missing.is_empty() {
                out.push(issue(
                    Warning,
                    "cdtext-track-title",
                    None,
                    format!("CD-Text has no title for track {}", missing.join(", ")),
                ));
            }
        }
    }
    out
}

/// Rules for the whole project: the disc plus audio placement. `max_frames` is the
/// configured maximum CD length.
pub fn project(p: &Project, max_frames: u32) -> Vec<Issue> {
    let mut out = disc(&p.disc());
    if p.end > max_frames && p.end <= RED_BOOK_MAX_FRAMES {
        out.push(issue(
            Warning,
            "max-length",
            None,
            format!(
                "the disc is {}, longer than the configured maximum of {}",
                Msf::from_frames(p.end),
                Msf::from_frames(max_frames)
            ),
        ));
    }
    let end_samples = crate::msf::frames_to_samples(p.end);
    if p.audible_clips().any(|c| c.end() > end_samples) {
        out.push(issue(
            Warning,
            "audio-after-end",
            None,
            "audio continues after the CD end marker and will be cut".into(),
        ));
    }
    if p.clips.iter().any(|c| c.muted) || p.lanes.iter().any(|l| l.muted) {
        out.push(issue(
            Warning,
            "muted",
            None,
            "some clips or lanes are muted and will be silent".into(),
        ));
    }
    for s in &p.sources {
        if !s.path.exists() && s.converted.as_ref().is_none_or(|c| !c.exists()) {
            out.push(issue(
                Error,
                "missing-file",
                None,
                format!("audio file missing: {}", s.path.display()),
            ));
        }
    }
    out
}
