//! Track and whole-disc audio files: WAV (RIFF, or RF64 past 4 GB) with RIFF INFO, BWF and
//! ID3, AIFF with ID3, FLAC with Vorbis comments and a cover picture, MP3 (LAME) with ID3, and
//! Ogg Vorbis with Vorbis comments and a cover picture.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::num::{NonZeroU8, NonZeroU32};
use std::path::{Path, PathBuf};

use base64::Engine;
use flacenc::bitsink::ByteSink;
use flacenc::component::{BitRepr, StreamInfo};
use flacenc::error::{Verified, Verify};
use flacenc::source::{Context, Fill, FrameBuf};
use serde::{Deserialize, Serialize};

use super::image::{self, Image};
use crate::audio::mix::Quantizer;
use crate::audio::pcm::f64_to_extended;
use crate::audio::render::Render;
use crate::cdtext::GENRES;
use crate::error::IoContext;
use crate::msf::{FIRST_PREGAP, SAMPLE_RATE, frames_to_samples};
use crate::project::{FileTags, PROJECT_RATES, Project};
use crate::{Error, Result};

pub const SAMPLE_RATES: [u32; 8] = PROJECT_RATES;
/// Rates the MP3 and Ogg Vorbis encoders are given.
pub const LOSSY_RATES: [u32; 2] = [44_100, 48_000];
pub const MP3_BITRATES: [u32; 9] = [64, 96, 112, 128, 160, 192, 224, 256, 320];
const SOFTWARE: &str = "Wyvern DDP";
const BLOCK: usize = 16_384;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AudioFormat {
    #[default]
    Wav,
    Aiff,
    Flac,
    Mp3,
    Ogg,
}

impl AudioFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Wav => "wav",
            Self::Aiff => "aif",
            Self::Flac => "flac",
            Self::Mp3 => "mp3",
            Self::Ogg => "ogg",
        }
    }

    pub fn is_lossy(self) -> bool {
        matches!(self, Self::Mp3 | Self::Ogg)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioExportOptions {
    pub format: AudioFormat,
    /// One of [`SAMPLE_RATES`], or of [`LOSSY_RATES`] for MP3 and Ogg Vorbis.
    pub sample_rate: u32,
    /// 16, 24, or 32 for 32-bit float (WAV and AIFF only). Unused for MP3 and Ogg Vorbis.
    pub bit_depth: u16,
    pub dither: bool,
    pub include_own_pregap: bool,
    pub include_next_pregap: bool,
    pub write_riff_info: bool,
    /// BWF `bext` chunk, plus an `aXML` chunk with the ISRC.
    pub write_bwf: bool,
    /// ID3v2.4 in an `id3 ` (WAV) or `ID3 ` (AIFF) chunk.
    pub write_id3: bool,
    pub write_vorbis_comments: bool,
    pub include_cover: bool,
    /// Tokens: `{track}`, `{track:02}`, `{disc}`, `{disc_track}`, `{project}`, `{title}`,
    /// `{performer}`, `{album}`, `{album_performer}`, `{isrc}`, `{upc}`, `{rate}`, `{bits}`.
    /// `{track}` counts from 1 on each CD of a multi-CD project, `{disc_track}` over the
    /// whole project.
    pub filename_template: String,
    /// What `{project}` stands for.
    pub project_name: String,
    pub subfolder_from_album: bool,
    /// MP3: variable bitrate at `mp3_quality`, else constant bitrate at `mp3_bitrate`.
    pub mp3_vbr: bool,
    /// MP3 constant bitrate in kbit/s, one of [`MP3_BITRATES`].
    pub mp3_bitrate: u32,
    /// MP3 VBR quality, 0 (best, LAME V0) to 9.
    pub mp3_quality: u8,
    /// Ogg Vorbis quality, -0.1 to 1.0 (the oggenc scale divided by ten).
    pub ogg_quality: f32,
    /// FLAC compression level, 0 (fastest) to 8 (smallest), as in the reference encoder.
    pub flac_level: u8,
    /// Tracks to export, counted over the whole project from 0; empty exports every track.
    pub only: Vec<usize>,
}

impl Default for AudioExportOptions {
    fn default() -> Self {
        Self {
            format: AudioFormat::Wav,
            sample_rate: SAMPLE_RATE,
            bit_depth: 16,
            dither: true,
            include_own_pregap: false,
            include_next_pregap: true,
            write_riff_info: true,
            write_bwf: true,
            write_id3: true,
            write_vorbis_comments: true,
            include_cover: true,
            filename_template: "{track:02} {title}".into(),
            project_name: String::new(),
            subfolder_from_album: false,
            mp3_vbr: true,
            mp3_bitrate: 320,
            mp3_quality: 0,
            ogg_quality: 0.6,
            flac_level: 5,
            only: Vec::new(),
        }
    }
}

impl AudioExportOptions {
    fn check(&self, path: &Path) -> Result<()> {
        if self.format.is_lossy() {
            if !LOSSY_RATES.contains(&self.sample_rate) {
                return Err(bad(
                    path,
                    "MP3 and Ogg Vorbis files are made at 44.1 or 48 kHz",
                ));
            }
            if self.format == AudioFormat::Mp3
                && !self.mp3_vbr
                && !MP3_BITRATES.contains(&self.mp3_bitrate)
            {
                return Err(bad(
                    path,
                    format!("{} kbit/s is not an MP3 bitrate", self.mp3_bitrate),
                ));
            }
            return Ok(());
        }
        if !SAMPLE_RATES.contains(&self.sample_rate) {
            return Err(bad(
                path,
                format!("{} Hz is not a supported sample rate", self.sample_rate),
            ));
        }
        if self.format == AudioFormat::Flac && self.flac_level > 8 {
            return Err(bad(
                path,
                format!("FLAC level {} is not between 0 and 8", self.flac_level),
            ));
        }
        match (self.format, self.bit_depth) {
            (_, 16 | 24) | (AudioFormat::Wav | AudioFormat::Aiff, 32) => Ok(()),
            (AudioFormat::Flac, 32) => Err(bad(path, "FLAC cannot hold 32-bit float audio")),
            (_, b) => Err(bad(path, format!("{b}-bit audio is not supported"))),
        }
    }
}

fn bad(path: &Path, reason: impl ToString) -> Error {
    Error::Audio {
        path: path.to_path_buf(),
        reason: reason.to_string(),
    }
}

/// Text written into a file's tags.
#[derive(Debug, Default)]
struct Tags {
    title: String,
    performer: String,
    album: String,
    album_performer: String,
    songwriter: String,
    composer: String,
    arranger: String,
    message: String,
    genre: String,
    isrc: String,
    upc: String,
    year: String,
    /// Track number and total.
    track: Option<(u32, u32)>,
    cover: Option<(Vec<u8>, Image)>,
    extra: FileTags,
}

impl Tags {
    /// The lyricist, or the CD-Text songwriter when there is none.
    fn lyricist(&self) -> &str {
        if self.extra.lyricist.is_empty() {
            &self.songwriter
        } else {
            &self.extra.lyricist
        }
    }

    /// The songwriter, or the lyricist when there is none.
    fn writer(&self) -> &str {
        if self.songwriter.is_empty() {
            &self.extra.lyricist
        } else {
            &self.songwriter
        }
    }
}

pub(crate) fn album_genre(project: &Project) -> String {
    project.album.genre.as_ref().map_or(String::new(), |g| {
        if !g.text.is_empty() {
            g.text.clone()
        } else if g.code >= 2 {
            GENRES.get(g.code as usize).copied().unwrap_or("").into()
        } else {
            String::new()
        }
    })
}

fn load_cover(project: &Project, opts: &AudioExportOptions) -> Result<Option<(Vec<u8>, Image)>> {
    let Some(path) = project.album.cover.as_ref().filter(|_| opts.include_cover) else {
        return Ok(None);
    };
    let data = fs::read(path).at(path)?;
    let img = image::inspect(&data)
        .ok_or_else(|| Error::Project(format!("cover {} must be a JPEG or PNG", path.display())))?;
    Ok(Some((data, img)))
}

fn disc_tags(project: &Project, opts: &AudioExportOptions) -> Result<Tags> {
    let a = &project.album.text;
    Ok(Tags {
        title: a.title.clone(),
        performer: a.performer.clone(),
        album: a.title.clone(),
        album_performer: a.performer.clone(),
        songwriter: a.songwriter.clone(),
        composer: a.composer.clone(),
        arranger: a.arranger.clone(),
        message: a.message.clone(),
        genre: album_genre(project),
        upc: project.disc().upc.unwrap_or_default(),
        year: project.album.year.trim().to_string(),
        cover: load_cover(project, opts)?,
        extra: trimmed(&project.album.tags),
        ..Default::default()
    })
}

fn track_tags(project: &Project, i: usize, opts: &AudioExportOptions) -> Result<Tags> {
    let disc = project.disc();
    let extra = trimmed(&project.tracks[i].tags.or(&project.album.tags));
    let t = &project.tracks[i].text;
    let a = &project.album.text;
    let performer = if t.performer.is_empty() {
        &a.performer
    } else {
        &t.performer
    };
    Ok(Tags {
        title: t.title.clone(),
        performer: performer.clone(),
        album: a.title.clone(),
        album_performer: a.performer.clone(),
        songwriter: t.songwriter.clone(),
        composer: t.composer.clone(),
        arranger: t.arranger.clone(),
        message: t.message.clone(),
        genre: album_genre(project),
        isrc: disc.tracks[i].isrc.clone().unwrap_or_default(),
        upc: disc.upc.unwrap_or_default(),
        year: project.album.year.trim().to_string(),
        track: Some((i as u32 + 1, disc.tracks.len() as u32)),
        cover: load_cover(project, opts)?,
        extra,
    })
}

fn trimmed(tags: &FileTags) -> FileTags {
    let mut t = tags.clone();
    for f in t.fields_mut() {
        *f = f.trim().to_string();
    }
    t
}

/// Expands the file name template for track `track_index` of the project and appends the
/// extension.
pub fn render_filename(project: &Project, track_index: usize, opts: &AudioExportOptions) -> String {
    let k = project.disc_of_track(track_index);
    let first = project.disc_spans()[k].tracks.start;
    filename(
        &project.disc_project(k),
        track_index - first,
        (k + 1, track_index + 1),
        opts,
    )
}

/// The file name of track `track_index` of a single CD; `numbers` are that CD's number in its
/// project and the track's number counted over the whole project.
fn filename(
    project: &Project,
    track_index: usize,
    numbers: (usize, usize),
    opts: &AudioExportOptions,
) -> String {
    let (disc_number, project_track) = numbers;
    let disc = project.disc();
    let track = project.tracks.get(track_index);
    let text = |f: fn(&crate::cdtext::TextFields) -> &String| {
        track.map(|t| f(&t.text).clone()).unwrap_or_default()
    };
    let n = track_index + 1;
    let number = |n: usize, spec: Option<&str>| match spec.and_then(|s| s.parse::<usize>().ok()) {
        Some(width) => format!("{n:0width$}"),
        None => n.to_string(),
    };
    let value = |name: &str, spec: Option<&str>| -> Option<String> {
        Some(match name {
            "track" => number(n, spec),
            "disc" => number(disc_number, spec),
            "disc_track" => number(project_track, spec),
            "project" => opts.project_name.clone(),
            "title" => text(|t| &t.title),
            "performer" => {
                let p = text(|t| &t.performer);
                if p.is_empty() {
                    project.album.text.performer.clone()
                } else {
                    p
                }
            }
            "album" => project.album.text.title.clone(),
            "album_performer" => project.album.text.performer.clone(),
            "isrc" => disc
                .tracks
                .get(track_index)
                .and_then(|t| t.isrc.clone())
                .unwrap_or_default(),
            "upc" => disc.upc.clone().unwrap_or_default(),
            "rate" => opts.sample_rate.to_string(),
            "bits" => opts.bit_depth.to_string(),
            _ => return None,
        })
    };
    let mut out = String::new();
    let mut rest = opts.filename_template.as_str();
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            out.push_str(&rest[open..]);
            rest = "";
            break;
        };
        let token = &after[..close];
        let (name, spec) = match token.split_once(':') {
            Some((n, s)) => (n, Some(s)),
            None => (token, None),
        };
        match value(name.trim(), spec) {
            Some(v) => out.push_str(&v),
            None => out.push_str(&rest[open..open + close + 2]),
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    let mut stem = sanitize(&out);
    if stem.is_empty() {
        stem = format!("Track {n:02}");
    }
    format!("{stem}.{}", opts.format.extension())
}

/// Makes a string safe as a file name on macOS, Windows and Linux.
pub(crate) fn sanitize(name: &str) -> String {
    let replaced: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    let mut s = replaced.split_whitespace().collect::<Vec<_>>().join(" ");
    s = s
        .trim_start_matches(['.', ' '])
        .trim_end_matches(['.', ' '])
        .to_string();
    if s.chars().count() > 180 {
        s = s
            .chars()
            .take(180)
            .collect::<String>()
            .trim_end()
            .to_string();
    }
    let base = s.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((base.starts_with("COM") || base.starts_with("LPT"))
            && base.len() == 4
            && base.as_bytes()[3].is_ascii_digit());
    if reserved {
        s.insert(0, '_');
    }
    s
}

/// Where the first track's file starts: index 01, or with a hidden track the end of the
/// first two seconds, which players cannot read.
fn first_track_start(project: &Project) -> Option<u32> {
    let t = project.tracks.first()?;
    Some(if t.hidden_audio {
        t.start.min(FIRST_PREGAP)
    } else {
        t.start
    })
}

/// Frames of track `i` of a single CD as exported: index 01 (or 00) to the track end.
fn track_region(project: &Project, i: usize, opts: &AudioExportOptions) -> Result<(u32, u32)> {
    let disc = project.disc();
    let t = disc
        .tracks
        .get(i)
        .ok_or_else(|| Error::Project(format!("there is no track {}", i + 1)))?;
    let from = if i == 0 && project.tracks[0].hidden_audio {
        first_track_start(project).unwrap_or(t.start)
    } else if opts.include_own_pregap {
        t.first()
    } else {
        t.start
    };
    let to = if opts.include_next_pregap {
        disc.tracks.get(i + 1).map_or(disc.lead_out, |n| n.start)
    } else {
        disc.track_end(i)
    };
    Ok((from, to))
}

fn album_dir(project: &Project, dir: &Path, opts: &AudioExportOptions) -> PathBuf {
    if !opts.subfolder_from_album {
        return dir.to_path_buf();
    }
    let name = sanitize(&project.album.text.title);
    dir.join(if name.is_empty() {
        "Untitled album".into()
    } else {
        name
    })
}

/// Writes one file per track of every CD into `dir` (or an album subfolder of it). Returns
/// the paths.
pub fn export_tracks(
    project: &Project,
    dir: &Path,
    opts: &AudioExportOptions,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<Vec<PathBuf>> {
    let dir = album_dir(project, dir, opts);
    fs::create_dir_all(&dir).at(&dir)?;
    let discs: Vec<Project> = (0..project.disc_count())
        .map(|k| project.disc_project(k))
        .collect();
    // (track over the project, (CD, track on that CD)) for every track exported.
    let tracks: Vec<(usize, (usize, usize))> = discs
        .iter()
        .enumerate()
        .flat_map(|(k, d)| (0..d.tracks.len()).map(move |i| (k, i)))
        .enumerate()
        .filter(|(n, _)| opts.only.is_empty() || opts.only.contains(n))
        .collect();
    let regions = tracks
        .iter()
        .map(|&(_, (k, i))| track_region(&discs[k], i, opts))
        .collect::<Result<Vec<_>>>()?;
    let total: u64 = regions
        .iter()
        .map(|(a, b)| b.saturating_sub(*a) as u64)
        .sum();
    let mut done = 0u64;
    let mut used = HashSet::new();
    let mut paths = Vec::new();
    for (&(n, (k, i)), (from, to)) in tracks.iter().zip(regions) {
        let disc = &discs[k];
        let name = filename(disc, i, (k + 1, n + 1), opts);
        let path = dir.join(unique_name(&name, &mut used));
        let tags = track_tags(disc, i, opts)?;
        let len = to.saturating_sub(from) as u64;
        export_region(disc, from, to, &path, opts, &tags, &mut |f| {
            progress((done as f32 + f * len as f32) / total.max(1) as f32)
        })?;
        done += len;
        paths.push(path);
    }
    Ok(paths)
}

/// `name`, or `name (2)` and so on if the name (ignoring case) was used before.
pub(crate) fn unique_name(name: &str, used: &mut HashSet<String>) -> String {
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    };
    let mut candidate = name.to_string();
    let mut n = 2;
    while !used.insert(candidate.to_lowercase()) {
        candidate = format!("{stem} ({n}){ext}");
        n += 1;
    }
    candidate
}

/// Writes track `index` (0-based, counted over the whole project) to `path`.
pub fn export_track(
    project: &Project,
    index: usize,
    path: &Path,
    opts: &AudioExportOptions,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<()> {
    let k = project.disc_of_track(index);
    let index = index - project.disc_spans()[k].tracks.start;
    let project = &project.disc_project(k);
    let (from, to) = track_region(project, index, opts)?;
    let tags = track_tags(project, index, opts)?;
    export_region(project, from, to, path, opts, &tags, progress)
}

/// Writes a single CD from track 1 index 01 (or its hidden audio) to the lead-out as one
/// file. For a multi-CD project, pass one [`Project::disc_project`].
pub fn export_whole_disc(
    project: &Project,
    path: &Path,
    opts: &AudioExportOptions,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<()> {
    let from = first_track_start(project)
        .ok_or_else(|| Error::Project("the project has no tracks".into()))?;
    export_disc_from(project, from, path, opts, progress)
}

/// Writes the disc from frame `from` to the lead-out with album tags.
pub(crate) fn export_disc_from(
    project: &Project,
    from: u32,
    path: &Path,
    opts: &AudioExportOptions,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<()> {
    let tags = disc_tags(project, opts)?;
    export_region(project, from, project.end, path, opts, &tags, progress)
}

fn export_region(
    project: &Project,
    from: u32,
    to: u32,
    path: &Path,
    opts: &AudioExportOptions,
    tags: &Tags,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<()> {
    opts.check(path)?;
    if to <= from {
        return Err(bad(path, "the region to export is empty"));
    }
    let rate = opts.sample_rate as u64;
    let start = frames_to_samples(from);
    let len = frames_to_samples(to - from);
    // Exact: every supported rate holds a whole number of samples per CD frame.
    let frames_out = len * rate / SAMPLE_RATE as u64;
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".partial");
    let tmp = PathBuf::from(tmp);
    let result = (|| {
        let mut sink: Box<dyn Sink> = match opts.format {
            AudioFormat::Wav => Box::new(WavSink::create(
                &tmp,
                opts,
                tags,
                frames_out,
                start * rate / SAMPLE_RATE as u64,
            )?),
            AudioFormat::Aiff => Box::new(AiffSink::create(&tmp, opts, tags, frames_out)?),
            AudioFormat::Flac => Box::new(FlacSink::create(&tmp, opts, tags)?),
            AudioFormat::Mp3 => Box::new(Mp3Sink::create(&tmp, opts, tags)?),
            AudioFormat::Ogg => Box::new(OggSink::create(&tmp, opts, tags)?),
        };
        render(project, start, len, opts.sample_rate, &mut *sink, progress)?;
        sink.finish()
    })();
    match result {
        Ok(()) => fs::rename(&tmp, path).at(path),
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            Err(e)
        }
    }
}

/// Mixes `len` timeline samples from `start` and feeds them to `sink` at `rate`.
fn render(
    project: &Project,
    start: u64,
    len: u64,
    rate: u32,
    sink: &mut dyn Sink,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<()> {
    let mut source = Render::new(project, start, rate)?;
    // Exact: `len` is whole CD frames and every rate is a multiple of 75.
    let total = len * rate as u64 / SAMPLE_RATE as u64;
    let mut buf = vec![0f32; 2 * BLOCK];
    let mut done = 0u64;
    while done < total {
        let n = (total - done).min(BLOCK as u64) as usize;
        source.read(&mut buf[..2 * n])?;
        sink.write(&buf[..2 * n])?;
        done += n as u64;
        if !progress(done as f32 / total as f32) {
            return Err(Error::Cancelled);
        }
    }
    Ok(())
}

trait Sink {
    /// Interleaved stereo at the output rate.
    fn write(&mut self, samples: &[f32]) -> Result<()>;
    fn finish(self: Box<Self>) -> Result<()>;
}

fn quantizer(opts: &AudioExportOptions) -> Quantizer {
    let mut q = Quantizer::new(opts.bit_depth.min(24) as u32);
    q.dither = opts.dither;
    q
}

/// Appends a RIFF-style chunk with its padding byte.
fn chunk(out: &mut Vec<u8>, id: &[u8; 4], body: &[u8], big_endian: bool) {
    out.extend_from_slice(id);
    let len = body.len() as u32;
    out.extend_from_slice(&if big_endian {
        len.to_be_bytes()
    } else {
        len.to_le_bytes()
    });
    out.extend_from_slice(body);
    if body.len() % 2 == 1 {
        out.push(0);
    }
}

struct WavSink {
    path: PathBuf,
    out: BufWriter<File>,
    bytes: usize,
    quantizer: Quantizer,
    buf: Vec<u8>,
}

impl WavSink {
    fn create(
        path: &Path,
        opts: &AudioExportOptions,
        tags: &Tags,
        frames: u64,
        time_reference: u64,
    ) -> Result<Self> {
        let bytes = (opts.bit_depth / 8) as usize;
        let float = opts.bit_depth == 32;
        let block = 2 * bytes as u16;
        let rate = opts.sample_rate;

        let mut fmt = Vec::new();
        fmt.extend_from_slice(&(if float { 3u16 } else { 1 }).to_le_bytes());
        fmt.extend_from_slice(&2u16.to_le_bytes());
        fmt.extend_from_slice(&rate.to_le_bytes());
        fmt.extend_from_slice(&(rate * block as u32).to_le_bytes());
        fmt.extend_from_slice(&block.to_le_bytes());
        fmt.extend_from_slice(&opts.bit_depth.to_le_bytes());
        if float {
            fmt.extend_from_slice(&0u16.to_le_bytes());
        }
        let mut meta = Vec::new();
        chunk(&mut meta, b"fmt ", &fmt, false);
        if float {
            chunk(
                &mut meta,
                b"fact",
                &(frames.min(u32::MAX as u64) as u32).to_le_bytes(),
                false,
            );
        }
        if opts.write_bwf {
            chunk(
                &mut meta,
                b"bext",
                &bext(tags, time_reference, rate, opts.bit_depth),
                false,
            );
            if !tags.isrc.is_empty() {
                chunk(&mut meta, b"axml", axml(&tags.isrc).as_bytes(), false);
            }
        }
        if opts.write_riff_info {
            chunk(&mut meta, b"LIST", &riff_info(tags), false);
        }
        if opts.write_id3 {
            chunk(&mut meta, b"id3 ", &id3_tag(tags, path)?, false);
        }

        let data_len = frames * block as u64;
        // WAVE id, the ds64/JUNK chunk, metadata, data header, data.
        let riff_len = 4 + 36 + meta.len() as u64 + 8 + data_len;
        let rf64 = riff_len > u32::MAX as u64;
        let mut h = Vec::with_capacity(meta.len() + 64);
        h.extend_from_slice(if rf64 { b"RF64" } else { b"RIFF" });
        h.extend_from_slice(&(riff_len.min(u32::MAX as u64) as u32).to_le_bytes());
        h.extend_from_slice(b"WAVE");
        // A JUNK chunk keeps room for ds64 so both layouts are the same size.
        let mut ds64 = Vec::with_capacity(28);
        if rf64 {
            ds64.extend_from_slice(&riff_len.to_le_bytes());
            ds64.extend_from_slice(&data_len.to_le_bytes());
            ds64.extend_from_slice(&frames.to_le_bytes());
            ds64.extend_from_slice(&0u32.to_le_bytes());
        } else {
            ds64.resize(28, 0);
        }
        chunk(&mut h, if rf64 { b"ds64" } else { b"JUNK" }, &ds64, false);
        h.extend_from_slice(&meta);
        h.extend_from_slice(b"data");
        h.extend_from_slice(&(data_len.min(u32::MAX as u64) as u32).to_le_bytes());

        let mut out = BufWriter::with_capacity(1 << 20, File::create(path).at(path)?);
        out.write_all(&h).at(path)?;
        Ok(Self {
            path: path.to_path_buf(),
            out,
            bytes,
            quantizer: quantizer(opts),
            buf: Vec::new(),
        })
    }
}

impl Sink for WavSink {
    fn write(&mut self, samples: &[f32]) -> Result<()> {
        self.buf.clear();
        for &s in samples {
            if self.bytes == 4 {
                self.buf.extend_from_slice(&s.to_le_bytes());
            } else {
                let v = self.quantizer.quantize(s);
                self.buf.extend_from_slice(&v.to_le_bytes()[..self.bytes]);
            }
        }
        self.out.write_all(&self.buf).at(&self.path)
    }

    fn finish(mut self: Box<Self>) -> Result<()> {
        self.out.flush().at(&self.path)
    }
}

struct AiffSink {
    path: PathBuf,
    out: BufWriter<File>,
    bytes: usize,
    quantizer: Quantizer,
    buf: Vec<u8>,
}

impl AiffSink {
    fn create(path: &Path, opts: &AudioExportOptions, tags: &Tags, frames: u64) -> Result<Self> {
        let bytes = (opts.bit_depth / 8) as usize;
        let float = opts.bit_depth == 32;
        let data_len = frames * 2 * bytes as u64;

        let mut comm = Vec::new();
        comm.extend_from_slice(&2u16.to_be_bytes());
        comm.extend_from_slice(&(frames.min(u32::MAX as u64) as u32).to_be_bytes());
        comm.extend_from_slice(&opts.bit_depth.to_be_bytes());
        comm.extend_from_slice(&f64_to_extended(opts.sample_rate as f64));
        let mut meta = Vec::new();
        if float {
            comm.extend_from_slice(b"fl32");
            let name = b"32-bit floating point";
            comm.push(name.len() as u8);
            comm.extend_from_slice(name);
            if (name.len() + 1) % 2 == 1 {
                comm.push(0);
            }
            chunk(&mut meta, b"FVER", &0xA280_5140u32.to_be_bytes(), true);
        }
        chunk(&mut meta, b"COMM", &comm, true);
        if opts.write_id3 {
            chunk(&mut meta, b"ID3 ", &id3_tag(tags, path)?, true);
        }
        let form_len = 4 + meta.len() as u64 + 16 + data_len;
        if form_len > u32::MAX as u64 {
            return Err(bad(
                path,
                "an AIFF file cannot hold more than 4 GB; export WAV (RF64) or FLAC instead",
            ));
        }
        let mut h = Vec::with_capacity(meta.len() + 32);
        h.extend_from_slice(b"FORM");
        h.extend_from_slice(&(form_len as u32).to_be_bytes());
        h.extend_from_slice(if float { b"AIFC" } else { b"AIFF" });
        h.extend_from_slice(&meta);
        h.extend_from_slice(b"SSND");
        h.extend_from_slice(&((8 + data_len) as u32).to_be_bytes());
        h.extend_from_slice(&[0; 8]);

        let mut out = BufWriter::with_capacity(1 << 20, File::create(path).at(path)?);
        out.write_all(&h).at(path)?;
        Ok(Self {
            path: path.to_path_buf(),
            out,
            bytes,
            quantizer: quantizer(opts),
            buf: Vec::new(),
        })
    }
}

impl Sink for AiffSink {
    fn write(&mut self, samples: &[f32]) -> Result<()> {
        self.buf.clear();
        for &s in samples {
            if self.bytes == 4 {
                self.buf.extend_from_slice(&s.to_be_bytes());
            } else {
                let v = self.quantizer.quantize(s);
                self.buf
                    .extend_from_slice(&v.to_be_bytes()[4 - self.bytes..]);
            }
        }
        self.out.write_all(&self.buf).at(&self.path)
    }

    fn finish(mut self: Box<Self>) -> Result<()> {
        self.out.flush().at(&self.path)
    }
}

/// Encoder settings and block size close to the reference encoder's level 0 to 8.
fn flac_config(level: u8) -> (flacenc::config::Encoder, usize) {
    let mut c = flacenc::config::Encoder::default();
    let block = if level <= 2 { 1_152 } else { 4_096 };
    c.block_size = block;
    let stereo = !matches!(level, 0 | 3);
    c.stereo_coding.use_leftside = stereo;
    c.stereo_coding.use_rightside = stereo;
    c.stereo_coding.use_midside = stereo;
    c.subframe_coding.use_lpc = level >= 3;
    c.subframe_coding.qlpc.lpc_order = match level {
        0..=3 => 6,
        4 | 5 => 8,
        6 => 10,
        _ => 12,
    };
    if matches!(level, 2 | 8) {
        c.subframe_coding.fixed.order_sel = flacenc::config::OrderSel::BitCount;
    }
    (c, block)
}

/// Streams FLAC frames, then fills in STREAMINFO once totals and the MD5 are known.
struct FlacSink {
    path: PathBuf,
    out: BufWriter<File>,
    quantizer: Quantizer,
    config: Verified<flacenc::config::Encoder>,
    info: StreamInfo,
    framebuf: FrameBuf,
    context: Context,
    pending: Vec<i32>,
    frame_number: usize,
    frame_sizes: (usize, usize),
    block: usize,
}

impl FlacSink {
    fn create(path: &Path, opts: &AudioExportOptions, tags: &Tags) -> Result<Self> {
        let flac_err = |e: &dyn std::fmt::Display| bad(path, format!("FLAC encoder: {e}"));
        let bits = opts.bit_depth as usize;
        let info = StreamInfo::new(opts.sample_rate as usize, 2, bits).map_err(|e| flac_err(&e))?;
        let (config, block) = flac_config(opts.flac_level);
        let config = config.into_verified().map_err(|(_, e)| flac_err(&e))?;

        let mut blocks: Vec<(u8, Vec<u8>)> = Vec::new();
        if opts.write_vorbis_comments {
            blocks.push((4, vorbis_comment(tags)));
        }
        if let Some((data, img)) = &tags.cover {
            blocks.push((6, flac_picture(data, img)));
        }
        let mut h = b"fLaC".to_vec();
        let mut header = |kind: u8, body: &[u8], last: bool| -> Result<()> {
            if body.len() >= 1 << 24 {
                return Err(bad(path, "metadata block too large for FLAC (16 MB)"));
            }
            h.push(kind | if last { 0x80 } else { 0 });
            h.extend_from_slice(&(body.len() as u32).to_be_bytes()[1..]);
            h.extend_from_slice(body);
            Ok(())
        };
        header(0, &[0; 34], blocks.is_empty())?;
        for (i, (kind, body)) in blocks.iter().enumerate() {
            header(*kind, body, i + 1 == blocks.len())?;
        }
        let mut out = BufWriter::with_capacity(1 << 20, File::create(path).at(path)?);
        out.write_all(&h).at(path)?;
        Ok(Self {
            path: path.to_path_buf(),
            out,
            quantizer: quantizer(opts),
            config,
            info,
            framebuf: FrameBuf::with_size(2, block).map_err(|e| flac_err(&e))?,
            context: Context::new(bits, 2),
            pending: Vec::with_capacity(4 * block),
            frame_number: 0,
            frame_sizes: (usize::MAX, 0),
            block,
        })
    }

    fn encode(&mut self, samples: &[i32]) -> Result<()> {
        let path = &self.path;
        let err = |e: &dyn std::fmt::Display| bad(path, format!("FLAC encoder: {e}"));
        self.framebuf
            .fill_interleaved(samples)
            .map_err(|e| err(&e))?;
        self.context
            .fill_interleaved(samples)
            .map_err(|e| err(&e))?;
        let frame = flacenc::encode_fixed_size_frame(
            &self.config,
            &self.framebuf,
            self.frame_number,
            &self.info,
        )
        .map_err(|e| err(&e))?;
        let bytes = flac_bytes(&frame).map_err(|e| err(&e))?;
        self.frame_sizes = (
            self.frame_sizes.0.min(bytes.len()),
            self.frame_sizes.1.max(bytes.len()),
        );
        self.frame_number += 1;
        self.out.write_all(&bytes).at(&self.path)
    }
}

impl Sink for FlacSink {
    fn write(&mut self, samples: &[f32]) -> Result<()> {
        for &s in samples {
            let v = self.quantizer.quantize(s);
            self.pending.push(v);
        }
        let block = 2 * self.block;
        let mut at = 0;
        let pending = std::mem::take(&mut self.pending);
        while pending.len() - at >= block {
            self.encode(&pending[at..at + block])?;
            at += block;
        }
        self.pending = pending[at..].to_vec();
        Ok(())
    }

    fn finish(mut self: Box<Self>) -> Result<()> {
        if !self.pending.is_empty() {
            let rest = std::mem::take(&mut self.pending);
            self.encode(&rest)?;
        }
        let path = self.path.clone();
        let err = |e: &dyn std::fmt::Display| bad(&path, format!("FLAC encoder: {e}"));
        let mut info = self.info.clone();
        info.set_block_sizes(self.block, self.block)
            .map_err(|e| err(&e))?;
        if self.frame_number > 0 {
            info.set_frame_sizes(self.frame_sizes.0, self.frame_sizes.1)
                .map_err(|e| err(&e))?;
        }
        info.set_md5_digest(&self.context.md5_digest());
        info.set_total_samples(self.context.total_samples());
        self.out.seek(SeekFrom::Start(8)).at(&path)?;
        let bytes = flac_bytes(&info).map_err(|e| err(&e))?;
        self.out.write_all(&bytes).at(&path)?;
        self.out.flush().at(&path)
    }
}

/// Encodes with LAME behind an ID3v2.4 tag, then fills in the LAME info frame so players know
/// the encoder delay and padding.
struct Mp3Sink {
    path: PathBuf,
    out: BufWriter<File>,
    encoder: mp3lame_encoder::Encoder,
    buf: Vec<u8>,
    audio_start: u64,
}

impl Mp3Sink {
    fn create(path: &Path, opts: &AudioExportOptions, tags: &Tags) -> Result<Self> {
        use mp3lame_encoder::{Bitrate, Builder, Quality, VbrMode};
        let err = |e: &dyn std::fmt::Display| bad(path, format!("MP3 encoder: {e}"));
        let mut b = Builder::new().ok_or_else(|| bad(path, "MP3 encoder: LAME did not start"))?;
        b.set_num_channels(2).map_err(|e| err(&e))?;
        b.set_sample_rate(opts.sample_rate).map_err(|e| err(&e))?;
        // Otherwise LAME may pick a lower output rate for low bitrates.
        b.set_output_sample_rate(NonZeroU32::new(opts.sample_rate))
            .map_err(|e| err(&e))?;
        b.set_quality(Quality::NearBest).map_err(|e| err(&e))?;
        if opts.mp3_vbr {
            let q = match opts.mp3_quality {
                0 => Quality::Best,
                1 => Quality::SecondBest,
                2 => Quality::NearBest,
                3 => Quality::VeryNice,
                4 => Quality::Nice,
                5 => Quality::Good,
                6 => Quality::Decent,
                7 => Quality::Ok,
                8 => Quality::SecondWorst,
                _ => Quality::Worst,
            };
            b.set_vbr_mode(VbrMode::Mtrh).map_err(|e| err(&e))?;
            b.set_vbr_quality(q).map_err(|e| err(&e))?;
        } else {
            let rate = match opts.mp3_bitrate {
                64 => Bitrate::Kbps64,
                96 => Bitrate::Kbps96,
                112 => Bitrate::Kbps112,
                128 => Bitrate::Kbps128,
                160 => Bitrate::Kbps160,
                192 => Bitrate::Kbps192,
                224 => Bitrate::Kbps224,
                256 => Bitrate::Kbps256,
                _ => Bitrate::Kbps320,
            };
            b.set_vbr_mode(VbrMode::Off).map_err(|e| err(&e))?;
            b.set_brate(rate).map_err(|e| err(&e))?;
        }
        b.set_to_write_vbr_tag(true).map_err(|e| err(&e))?;
        let encoder = b.build().map_err(|e| err(&e))?;
        let mut out = BufWriter::with_capacity(1 << 20, File::create(path).at(path)?);
        let mut audio_start = 0;
        if opts.write_id3 {
            let tag = id3_tag(tags, path)?;
            out.write_all(&tag).at(path)?;
            audio_start = tag.len() as u64;
        }
        Ok(Self {
            path: path.to_path_buf(),
            out,
            encoder,
            buf: Vec::new(),
            audio_start,
        })
    }
}

impl Sink for Mp3Sink {
    fn write(&mut self, samples: &[f32]) -> Result<()> {
        self.buf.clear();
        self.buf
            .reserve(mp3lame_encoder::max_required_buffer_size(samples.len() / 2));
        self.encoder
            .encode_to_vec(mp3lame_encoder::InterleavedPcm(samples), &mut self.buf)
            .map_err(|e| bad(&self.path, format!("MP3 encoder: {e}")))?;
        self.out.write_all(&self.buf).at(&self.path)
    }

    fn finish(mut self: Box<Self>) -> Result<()> {
        let path = self.path.clone();
        self.buf.clear();
        self.buf.reserve(7200);
        self.encoder
            .flush_to_vec::<mp3lame_encoder::FlushGap>(&mut self.buf)
            .map_err(|e| bad(&path, format!("MP3 encoder: {e}")))?;
        self.out.write_all(&self.buf).at(&path)?;
        let mut info = Vec::with_capacity(self.encoder.lame_tag_size());
        // LAME wrote a placeholder of this size as the first frame.
        if self.encoder.lame_tag_encode_to_vec(&mut info).is_some() {
            self.out.seek(SeekFrom::Start(self.audio_start)).at(&path)?;
            self.out.write_all(&info).at(&path)?;
        }
        self.out.flush().at(&path)
    }
}

/// Encodes with libvorbis (aoTuV) in quality mode; comments and the cover go in the header.
struct OggSink {
    path: PathBuf,
    encoder: vorbis_rs::VorbisEncoder<BufWriter<File>>,
    planar: [Vec<f32>; 2],
}

impl OggSink {
    fn create(path: &Path, opts: &AudioExportOptions, tags: &Tags) -> Result<Self> {
        use vorbis_rs::{VorbisBitrateManagementStrategy, VorbisEncoderBuilder};
        let err = |e: &dyn std::fmt::Display| bad(path, format!("Ogg Vorbis encoder: {e}"));
        let out = BufWriter::with_capacity(1 << 20, File::create(path).at(path)?);
        let rate = NonZeroU32::new(opts.sample_rate).ok_or_else(|| bad(path, "no sample rate"))?;
        let mut b = VorbisEncoderBuilder::new(rate, NonZeroU8::new(2).unwrap(), out)
            .map_err(|e| err(&e))?;
        b.bitrate_management_strategy(VorbisBitrateManagementStrategy::QualityVbr {
            target_quality: opts.ogg_quality.clamp(-0.1, 1.0),
        });
        if opts.write_vorbis_comments {
            b.comment_tags(comment_fields(tags)).map_err(|e| err(&e))?;
        }
        if let Some((data, img)) = &tags.cover {
            let block = base64::engine::general_purpose::STANDARD.encode(flac_picture(data, img));
            b.comment_tag("METADATA_BLOCK_PICTURE", block)
                .map_err(|e| err(&e))?;
        }
        Ok(Self {
            path: path.to_path_buf(),
            encoder: b.build().map_err(|e| err(&e))?,
            planar: [Vec::new(), Vec::new()],
        })
    }
}

impl Sink for OggSink {
    fn write(&mut self, samples: &[f32]) -> Result<()> {
        // libvorbis slows down badly on very large blocks.
        for block in samples.chunks(2 * 4096) {
            for p in &mut self.planar {
                p.clear();
            }
            for f in block.chunks(2) {
                self.planar[0].push(f[0]);
                self.planar[1].push(f[1]);
            }
            self.encoder
                .encode_audio_block(&self.planar)
                .map_err(|e| bad(&self.path, format!("Ogg Vorbis encoder: {e}")))?;
        }
        Ok(())
    }

    fn finish(self: Box<Self>) -> Result<()> {
        let path = self.path.clone();
        let mut out = self
            .encoder
            .finish()
            .map_err(|e| bad(&path, format!("Ogg Vorbis encoder: {e}")))?;
        out.flush().at(&path)
    }
}

fn flac_bytes(c: &impl BitRepr) -> std::result::Result<Vec<u8>, String> {
    let mut sink = ByteSink::new();
    c.write(&mut sink).map_err(|e| e.to_string())?;
    Ok(sink.into_inner())
}

fn ascii_field(out: &mut Vec<u8>, s: &str, len: usize) {
    let mut b: Vec<u8> = s
        .chars()
        .map(|c| {
            if c.is_ascii() && !c.is_control() {
                c as u8
            } else {
                b'?'
            }
        })
        .take(len)
        .collect();
    b.resize(len, 0);
    out.extend_from_slice(&b);
}

/// BWF `bext` chunk, version 1.
fn bext(tags: &Tags, time_reference: u64, rate: u32, bits: u16) -> Vec<u8> {
    let description = match (tags.performer.is_empty(), tags.title.is_empty()) {
        (false, false) => format!("{} - {}", tags.performer, tags.title),
        (true, _) => tags.title.clone(),
        (false, true) => tags.performer.clone(),
    };
    let now = chrono::Local::now();
    let mut b = Vec::with_capacity(700);
    ascii_field(&mut b, &description, 256);
    ascii_field(&mut b, SOFTWARE, 32);
    ascii_field(&mut b, &tags.isrc, 32);
    ascii_field(&mut b, &now.format("%Y-%m-%d").to_string(), 10);
    ascii_field(&mut b, &now.format("%H:%M:%S").to_string(), 8);
    b.extend_from_slice(&time_reference.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.resize(b.len() + 64 + 190, 0);
    let format = if bits == 32 { "FLOAT" } else { "PCM" };
    b.extend_from_slice(
        format!("A={format},F={rate},W={bits},M=stereo,T={SOFTWARE}\r\n").as_bytes(),
    );
    b
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// EBU Tech 3352 ISRC carried in an EBUCore `aXML` chunk.
fn axml(isrc: &str) -> String {
    format!(
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8"?>"#,
            r#"<ebuCoreMain xmlns="urn:ebu:metadata-schema:ebuCore_2014" xmlns:dc="http://purl.org/dc/elements/1.1/">"#,
            r#"<coreMetadata><identifier typeLabel="GUID" typeDefinition="Globally Unique Identifier" "#,
            r#"formatLabel="ISRC" formatDefinition="International Standard Recording Code">"#,
            r#"<dc:identifier>ISRC:{}</dc:identifier></identifier></coreMetadata></ebuCoreMain>"#
        ),
        xml_escape(isrc)
    )
}

/// `INFO` list body (the caller wraps it in a `LIST` chunk).
fn riff_info(tags: &Tags) -> Vec<u8> {
    let track = tags.track.map(|(n, _)| n.to_string()).unwrap_or_default();
    let fields: [(&[u8; 4], &str); 12] = [
        (b"INAM", &tags.title),
        (b"IART", &tags.performer),
        (b"IPRD", &tags.album),
        (b"IWRI", tags.writer()),
        (b"IMUS", &tags.composer),
        (b"ICMT", &tags.message),
        (b"IGNR", &tags.genre),
        (b"ICRD", &tags.year),
        (b"ICOP", &tags.extra.copyright),
        (b"ILNG", &tags.extra.language),
        (b"ITRK", &track),
        (b"ISFT", SOFTWARE),
    ];
    let mut b = b"INFO".to_vec();
    for (id, value) in fields {
        if !value.is_empty() {
            let mut v = value.as_bytes().to_vec();
            v.push(0);
            chunk(&mut b, id, &v, false);
        }
    }
    b
}

fn id3_tag(tags: &Tags, path: &Path) -> Result<Vec<u8>> {
    use id3::frame::{Comment, ExtendedText, Lyrics, Picture, PictureType};
    use id3::{Frame, Tag, TagLike, Version};
    let mut t = Tag::new();
    let set = |t: &mut Tag, id: &str, v: &str| {
        if !v.is_empty() {
            t.add_frame(Frame::text(id, v));
        }
    };
    set(&mut t, "TIT2", &tags.title);
    set(&mut t, "TPE1", &tags.performer);
    set(&mut t, "TALB", &tags.album);
    set(&mut t, "TPE2", &tags.album_performer);
    set(&mut t, "TEXT", tags.lyricist());
    set(&mut t, "TCOM", &tags.composer);
    set(&mut t, "TCON", &tags.genre);
    set(&mut t, "TSRC", &tags.isrc);
    set(&mut t, "TDRC", &tags.year);
    let x = &tags.extra;
    for (id, value) in [
        ("TIT3", &x.subtitle),
        ("TPE3", &x.conductor),
        ("TPE4", &x.remixer),
        ("TPUB", &x.publisher),
        ("TCOP", &x.copyright),
        ("TMOO", &x.mood),
        ("TIT1", &x.content_group),
        ("TBPM", &x.bpm),
        ("TKEY", &x.key),
        ("TLAN", &x.language),
        ("TOPE", &x.original_artist),
        ("TOAL", &x.original_album),
        ("TOLY", &x.original_lyricist),
        ("TDOR", &x.original_year),
    ] {
        set(&mut t, id, value);
    }
    if !x.lyrics.is_empty() {
        let lang = &x.language;
        t.add_frame(Lyrics {
            // ID3 wants a three-letter ISO 639-2 code; XXX marks it unknown.
            lang: if lang.len() == 3 && lang.chars().all(|c| c.is_ascii_alphabetic()) {
                lang.to_ascii_lowercase()
            } else {
                "XXX".into()
            },
            description: String::new(),
            text: x.lyrics.clone(),
        });
    }
    if let Some((n, total)) = tags.track {
        t.set_track(n);
        t.set_total_tracks(total);
    }
    for (description, value) in [("ARRANGER", &tags.arranger), ("BARCODE", &tags.upc)] {
        if !value.is_empty() {
            t.add_frame(ExtendedText {
                description: description.into(),
                value: value.clone(),
            });
        }
    }
    if !tags.message.is_empty() {
        t.add_frame(Comment {
            lang: "eng".into(),
            description: String::new(),
            text: tags.message.clone(),
        });
    }
    if let Some((data, img)) = &tags.cover {
        t.add_frame(Picture {
            mime_type: img.mime().into(),
            picture_type: PictureType::CoverFront,
            description: String::new(),
            data: data.clone(),
        });
    }
    let mut out = Vec::new();
    t.write_to(&mut out, Version::Id3v24)
        .map_err(|e| bad(path, format!("ID3: {e}")))?;
    Ok(out)
}

/// Vorbis comment fields with a value, shared by FLAC and Ogg Vorbis.
fn comment_fields(tags: &Tags) -> Vec<(&'static str, String)> {
    let (track, total) = tags
        .track
        .map(|(n, t)| (n.to_string(), t.to_string()))
        .unwrap_or_default();
    [
        ("TITLE", tags.title.clone()),
        ("ARTIST", tags.performer.clone()),
        ("ALBUM", tags.album.clone()),
        ("ALBUMARTIST", tags.album_performer.clone()),
        ("LYRICIST", tags.lyricist().to_string()),
        ("COMPOSER", tags.composer.clone()),
        ("ARRANGER", tags.arranger.clone()),
        ("COMMENT", tags.message.clone()),
        ("GENRE", tags.genre.clone()),
        ("ISRC", tags.isrc.clone()),
        ("DATE", tags.year.clone()),
        ("TRACKNUMBER", track),
        ("TRACKTOTAL", total),
        ("BARCODE", tags.upc.clone()),
        ("SUBTITLE", tags.extra.subtitle.clone()),
        ("CONDUCTOR", tags.extra.conductor.clone()),
        ("REMIXER", tags.extra.remixer.clone()),
        ("PUBLISHER", tags.extra.publisher.clone()),
        ("COPYRIGHT", tags.extra.copyright.clone()),
        ("MOOD", tags.extra.mood.clone()),
        ("GROUPING", tags.extra.content_group.clone()),
        ("BPM", tags.extra.bpm.clone()),
        ("KEY", tags.extra.key.clone()),
        ("LANGUAGE", tags.extra.language.clone()),
        ("LYRICS", tags.extra.lyrics.clone()),
        ("ORIGINALARTIST", tags.extra.original_artist.clone()),
        ("ORIGINALALBUM", tags.extra.original_album.clone()),
        ("ORIGINALLYRICIST", tags.extra.original_lyricist.clone()),
        ("ORIGINALYEAR", tags.extra.original_year.clone()),
    ]
    .into_iter()
    .filter(|(_, v)| !v.is_empty())
    .collect()
}

fn vorbis_comment(tags: &Tags) -> Vec<u8> {
    let entries: Vec<String> = comment_fields(tags)
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect();
    let mut b = Vec::new();
    b.extend_from_slice(&(SOFTWARE.len() as u32).to_le_bytes());
    b.extend_from_slice(SOFTWARE.as_bytes());
    b.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for e in entries {
        b.extend_from_slice(&(e.len() as u32).to_le_bytes());
        b.extend_from_slice(e.as_bytes());
    }
    b
}

fn flac_picture(data: &[u8], img: &Image) -> Vec<u8> {
    let mut b = Vec::with_capacity(data.len() + 64);
    let mime = img.mime();
    b.extend_from_slice(&3u32.to_be_bytes());
    b.extend_from_slice(&(mime.len() as u32).to_be_bytes());
    b.extend_from_slice(mime.as_bytes());
    b.extend_from_slice(&0u32.to_be_bytes());
    b.extend_from_slice(&img.width.to_be_bytes());
    b.extend_from_slice(&img.height.to_be_bytes());
    b.extend_from_slice(&(img.components as u32 * img.bits as u32).to_be_bytes());
    b.extend_from_slice(&0u32.to_be_bytes());
    b.extend_from_slice(&(data.len() as u32).to_be_bytes());
    b.extend_from_slice(data);
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_wav_becomes_rf64() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("big.wav");
        let opts = AudioExportOptions {
            write_bwf: false,
            write_id3: false,
            write_riff_info: false,
            ..Default::default()
        };
        let frames = 1_200_000_000u64;
        let sink = WavSink::create(&path, &opts, &Tags::default(), frames, 0).unwrap();
        Box::new(sink).finish().unwrap();
        let h = fs::read(&path).unwrap();
        assert_eq!(&h[0..4], b"RF64");
        assert_eq!(&h[4..8], &[0xFF; 4]);
        assert_eq!(&h[12..16], b"ds64");
        let data = u64::from_le_bytes(h[28..36].try_into().unwrap());
        assert_eq!(data, frames * 4);
        assert_eq!(u64::from_le_bytes(h[36..44].try_into().unwrap()), frames);
        assert_eq!(&h[h.len() - 8..h.len() - 4], b"data");
        assert_eq!(&h[h.len() - 4..], &[0xFF; 4]);
    }

    #[test]
    fn sanitises_file_names() {
        assert_eq!(sanitize(" a/b:c*d?  e. "), "a_b_c_d_ e");
        assert_eq!(sanitize("con"), "_con");
        assert_eq!(sanitize("COM1.txt"), "_COM1.txt");
        assert_eq!(sanitize("Console"), "Console");
        assert_eq!(sanitize("..hidden"), "hidden");
    }

    #[test]
    fn de_duplicates_names() {
        let mut used = HashSet::new();
        assert_eq!(unique_name("A.wav", &mut used), "A.wav");
        assert_eq!(unique_name("a.wav", &mut used), "a (2).wav");
        assert_eq!(unique_name("A.wav", &mut used), "A (3).wav");
    }
}
