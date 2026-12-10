//! The editable project: audio sources placed as clips on lanes of one CD timeline, track and
//! index markers in CD frames, and disc metadata. Timeline sample 0 is disc time 00:00:00 and
//! all positions are at 44.1 kHz.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::cdtext::{CdText, Genre, LANGUAGE_ENGLISH, TextFields};
use crate::codes;
use crate::disc::{Disc, DiscTrack};
use crate::error::IoContext;
use crate::msf::{FIRST_PREGAP, SAMPLE_RATE, SAMPLES_PER_FRAME};
use crate::{Error, Result};

pub const FORMAT_VERSION: u32 = 1;
pub const EXTENSION: &str = "wyvern";
/// Rates a project can run at. The DDP is always written at 44.1 kHz.
pub const PROJECT_RATES: [u32; 8] = [
    44_100, 48_000, 88_200, 96_000, 176_400, 192_000, 352_800, 384_000,
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Album {
    pub text: TextFields,
    pub upc: String,
    pub genre: Option<Genre>,
    pub language: u8,
    pub master_id: String,
    pub cover: Option<PathBuf>,
    /// Release year, written to file tags only.
    pub year: String,
}

impl Default for Album {
    fn default() -> Self {
        Self {
            text: TextFields::default(),
            upc: String::new(),
            genre: None,
            language: LANGUAGE_ENGLISH,
            master_id: String::new(),
            cover: None,
            year: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChannelMap {
    /// Stereo as is; mono to both channels.
    #[default]
    Both,
    /// Mono (or the first channel) to the left channel only.
    Left,
    /// Mono (or the first channel) to the right channel only.
    Right,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SourceInfo {
    pub format: String,
    pub sample_rate: u32,
    pub channels: u16,
    pub bits: u16,
    pub float: bool,
    /// Sample frames at the original rate.
    pub frames: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub id: u64,
    pub path: PathBuf,
    pub info: SourceInfo,
    /// Float copy at the project rate, used when the original cannot be read directly.
    #[serde(default)]
    pub converted: Option<PathBuf>,
    /// Length in timeline (44.1 kHz) samples.
    pub length: u64,
    #[serde(default)]
    pub channel_map: ChannelMap,
    /// Raw 16-bit stereo data at this byte offset (DDP IMAGE.DAT), instead of a parsed file.
    #[serde(default)]
    pub raw_offset: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lane {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub muted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FadeCurve {
    Linear,
    #[default]
    EqualPower,
    Exponential,
    Logarithmic,
    SCurve,
    Cosine,
    ExponentialSteep,
    LogarithmicSteep,
    /// Drawn as points; see [`Fade::points`].
    Custom,
}

impl FadeCurve {
    /// Gain for position `t` in 0..=1 of a fade-in. A custom curve needs its points, so on its
    /// own it is linear; use [`crate::fade::FadeShape`] to evaluate a whole fade.
    pub fn gain(self, t: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear | Self::Custom => t,
            Self::EqualPower => (t * std::f64::consts::FRAC_PI_2).sin(),
            Self::Exponential => t * t,
            Self::Logarithmic => 1.0 - (1.0 - t) * (1.0 - t),
            Self::SCurve => (1.0 - (t * std::f64::consts::PI).cos()) / 2.0,
            Self::Cosine => 1.0 - (t * std::f64::consts::FRAC_PI_2).cos(),
            Self::ExponentialSteep => t * t * t,
            Self::LogarithmicSteep => 1.0 - (1.0 - t).powi(3),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Fade {
    /// Length in samples.
    pub length: u64,
    pub curve: FadeCurve,
    /// Inner points of a custom curve as [time, gain] in 0..=1, with time measured from the
    /// silent end, so a fade-out stores the mirror image of what is drawn. The curve always
    /// runs from (0, 0) to (1, 1).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<[f64; 2]>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Clip {
    pub id: u64,
    pub source: u64,
    pub lane: u64,
    pub name: String,
    /// Timeline position of the first sample.
    pub position: u64,
    /// First sample used from the source.
    pub offset: u64,
    pub length: u64,
    #[serde(default)]
    pub gain_db: f64,
    #[serde(default)]
    pub fade_in: Fade,
    #[serde(default)]
    pub fade_out: Fade,
    #[serde(default)]
    pub muted: bool,
}

impl Clip {
    pub fn end(&self) -> u64 {
        self.position + self.length
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Track {
    pub id: u64,
    /// Index 00 frame, if the track has a pregap. Ignored for track 1.
    #[serde(default)]
    pub pregap: Option<u32>,
    /// Index 01 frame.
    pub start: u32,
    /// Index 02 onwards, in frames.
    #[serde(default)]
    pub indexes: Vec<u32>,
    #[serde(default)]
    pub text: TextFields,
    #[serde(default)]
    pub isrc: String,
    #[serde(default)]
    pub copy_permitted: bool,
    #[serde(default)]
    pub pre_emphasis: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub format: u32,
    pub album: Album,
    pub sources: Vec<Source>,
    pub lanes: Vec<Lane>,
    pub clips: Vec<Clip>,
    /// Ordered by start.
    pub tracks: Vec<Track>,
    /// Lead-out frame (CD end).
    pub end: u32,
    pub next_id: u64,
    #[serde(default)]
    pub settings: ProjectSettings,
}

/// Choices that belong to one disc rather than to the app: they travel with the project file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectSettings {
    /// Rate the project plays and exports at, one of [`PROJECT_RATES`]. Positions stay in
    /// 1/44 100 s units at every rate.
    pub sample_rate: u32,
    pub max_minutes: u32,
    pub max_seconds: u32,
    /// Spacing used when audio is added, in CD frames.
    pub pause_frames: u32,
    pub before_first_track: u32,
    pub before_track: u32,
    pub after_track: u32,
    pub after_last_track: u32,
    pub new_lane_per_file: bool,
    pub checksum_file: String,
    pub upc_on_every_entry: bool,
    pub pq_notes: String,
    /// Track table columns shown; missing keys fall back to the app's defaults.
    pub columns: std::collections::BTreeMap<String, bool>,
    /// Track table column keys in display order; columns not listed follow in their usual order.
    pub column_order: Vec<String>,
}

impl Default for ProjectSettings {
    fn default() -> Self {
        Self {
            sample_rate: SAMPLE_RATE,
            max_minutes: 79,
            max_seconds: 48,
            pause_frames: 150,
            before_first_track: 32,
            before_track: 15,
            after_track: 3,
            after_last_track: 60,
            new_lane_per_file: false,
            checksum_file: "CHECKSUM.MD5".into(),
            upc_on_every_entry: true,
            pq_notes: String::new(),
            columns: Default::default(),
            column_order: Vec::new(),
        }
    }
}

impl Default for Project {
    fn default() -> Self {
        Self {
            format: FORMAT_VERSION,
            album: Album::default(),
            sources: Vec::new(),
            lanes: vec![Lane {
                id: 1,
                name: "1".into(),
                muted: false,
            }],
            clips: Vec::new(),
            tracks: Vec::new(),
            end: FIRST_PREGAP,
            next_id: 2,
            settings: ProjectSettings::default(),
        }
    }
}

impl Project {
    pub fn new_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// The project rate, or 44.1 kHz if the file holds one Wyvern does not support.
    pub fn rate(&self) -> u32 {
        let r = self.settings.sample_rate;
        if PROJECT_RATES.contains(&r) {
            r
        } else {
            SAMPLE_RATE
        }
    }

    pub fn source(&self, id: u64) -> Option<&Source> {
        self.sources.iter().find(|s| s.id == id)
    }

    pub fn lane(&self, id: u64) -> Option<&Lane> {
        self.lanes.iter().find(|l| l.id == id)
    }

    /// Clips that are heard: not muted and not on a muted lane.
    pub fn audible_clips(&self) -> impl Iterator<Item = &Clip> {
        self.clips
            .iter()
            .filter(|c| !c.muted && self.lane(c.lane).is_some_and(|l| !l.muted))
    }

    /// End of the last audible clip, in samples.
    pub fn audio_end(&self) -> u64 {
        self.audible_clips().map(Clip::end).max().unwrap_or(0)
    }

    pub fn sort_tracks(&mut self) {
        self.tracks.sort_by_key(|t| t.start);
    }

    /// End of track `i` in frames: next track's first marker, or the CD end.
    pub fn track_end(&self, i: usize) -> u32 {
        self.tracks.get(i + 1).map_or(self.end, |t| {
            t.pregap.filter(|p| *p < t.start).unwrap_or(t.start)
        })
    }

    /// The disc as it will be written, with codes normalised where they are valid.
    pub fn disc(&self) -> Disc {
        let tracks: Vec<DiscTrack> = self
            .tracks
            .iter()
            .enumerate()
            .map(|(i, t)| DiscTrack {
                pregap: if i == 0 {
                    None
                } else {
                    t.pregap.filter(|p| *p < t.start)
                },
                start: t.start,
                indexes: t.indexes.clone(),
                isrc: (!t.isrc.trim().is_empty())
                    .then(|| codes::normalize_isrc(&t.isrc).unwrap_or_else(|_| t.isrc.clone())),
                copy_permitted: t.copy_permitted,
                pre_emphasis: t.pre_emphasis,
            })
            .collect();
        let cdtext = CdText {
            album: self.album.text.clone(),
            tracks: self.tracks.iter().map(|t| t.text.clone()).collect(),
            genre: self.album.genre.clone(),
            first_track: 1,
            language: self.album.language,
        };
        Disc {
            tracks,
            lead_out: self.end,
            upc: (!self.album.upc.trim().is_empty()).then(|| {
                codes::normalize_upc_ean(&self.album.upc).unwrap_or_else(|_| self.album.upc.clone())
            }),
            cdtext: (!cdtext.is_empty()).then_some(cdtext),
        }
    }

    pub fn load(path: &Path) -> Result<Self> {
        let text = fs::read_to_string(path).at(path)?;
        let mut p: Project = serde_json::from_str(&text)?;
        if p.format > FORMAT_VERSION {
            return Err(Error::Project(format!(
                "{} was saved by a newer version of Wyvern",
                path.display()
            )));
        }
        let base = path.parent().unwrap_or(Path::new("."));
        for s in &mut p.sources {
            if s.path.is_relative() {
                s.path = base.join(&s.path);
            }
            // A conversion cache from another machine or a cleared cache is rebuilt on demand.
            if s.converted.as_ref().is_some_and(|c| !c.exists()) {
                s.converted = None;
            }
        }
        if let Some(c) = p.album.cover.as_mut().filter(|c| c.is_relative()) {
            *c = base.join(&*c);
        }
        Ok(p)
    }

    /// Saves as JSON, storing source paths relative to the project when they sit beside it.
    pub fn save(&self, path: &Path) -> Result<()> {
        let mut p = self.clone();
        if let Some(base) = path.parent() {
            for s in &mut p.sources {
                if let Ok(rel) = s.path.strip_prefix(base) {
                    s.path = rel.to_path_buf();
                }
            }
            if let Some(c) = p.album.cover.as_mut()
                && let Ok(rel) = c.strip_prefix(base)
            {
                *c = rel.to_path_buf();
            }
        }
        let json = serde_json::to_string_pretty(&p)?;
        let tmp = path.with_extension("wyvern.tmp");
        fs::write(&tmp, json).at(&tmp)?;
        fs::rename(&tmp, path).at(path)?;
        Ok(())
    }
}

pub fn frame_of(samples: u64) -> u32 {
    (samples / SAMPLES_PER_FRAME) as u32
}

pub fn frame_ceil(samples: u64) -> u32 {
    samples.div_ceil(SAMPLES_PER_FRAME) as u32
}
