//! Decoding of compressed audio, or audio at another rate than the project, into a float WAV
//! cache file at the project rate.

use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use md5::{Digest, Md5};
use rubato::audioadapter_buffers::direct::SequentialSliceOfVecs;
use rubato::{
    Async, FixedAsync, Indexing, Resampler, SincInterpolationParameters, SincInterpolationType,
    WindowFunction,
};
use symphonia::core::codecs::audio::{AudioCodecParameters, AudioDecoderOptions};
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, Track, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

use super::pcm::{PcmLayout, PcmReader};
use crate::error::IoContext;
use crate::project::{ChannelMap, SourceInfo};
use crate::{Error, Result};

fn bad(path: &Path, reason: impl ToString) -> Error {
    Error::Audio {
        path: path.to_path_buf(),
        reason: reason.to_string(),
    }
}

/// Reads stream information with symphonia (FLAC, MP3, Ogg Vorbis and others).
pub fn probe_compressed(path: &Path) -> Result<SourceInfo> {
    let (format, track) = open_symphonia(path)?;
    drop(format);
    let p = audio_params(path, &track)?;
    Ok(SourceInfo {
        format: path
            .extension()
            .map(|e| e.to_string_lossy().to_uppercase())
            .unwrap_or_default(),
        sample_rate: p
            .sample_rate
            .ok_or_else(|| bad(path, "unknown sample rate"))?,
        channels: p.channels.as_ref().map(|c| c.count() as u16).unwrap_or(2),
        bits: p.bits_per_sample.unwrap_or(16) as u16,
        float: false,
        frames: track.num_frames.unwrap_or(0),
    })
}

fn audio_params<'a>(path: &Path, track: &'a Track) -> Result<&'a AudioCodecParameters> {
    track
        .codec_params
        .as_ref()
        .and_then(|p| p.audio())
        .ok_or_else(|| bad(path, "no audio stream"))
}

fn open_symphonia(path: &Path) -> Result<(Box<dyn FormatReader>, Track)> {
    let file = File::open(path).at(path)?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let format = symphonia::default::get_probe()
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|e| bad(path, e))?;
    let track = format
        .first_track_known_codec(TrackType::Audio)
        .cloned()
        .ok_or_else(|| bad(path, "no audio stream"))?;
    Ok((format, track))
}

/// Cache file name for a source (one file, or a left and right pair) converted to `rate`,
/// stable across runs for the same file contents on disk.
pub fn cache_path(cache_dir: &Path, files: &[&Path], rate: u32) -> Result<PathBuf> {
    let mut key = String::new();
    for f in files {
        let meta = std::fs::metadata(f).at(f)?;
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        key.push_str(&format!("{}|{}|{}|", f.display(), meta.len(), mtime));
    }
    key.push_str(&rate.to_string());
    let hash: String = Md5::digest(key.as_bytes())[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let stem = files[0]
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    Ok(cache_dir.join(format!("{stem}-{hash}.wav")))
}

/// Streams interleaved stereo f32 into a 32-bit float WAV, patching sizes at the end.
struct FloatWavWriter {
    path: PathBuf,
    out: BufWriter<File>,
    frames: u64,
    rate: u32,
}

impl FloatWavWriter {
    fn create(path: &Path, rate: u32) -> Result<Self> {
        let mut out = BufWriter::new(File::create(path).at(path)?);
        let mut h = Vec::with_capacity(44);
        h.extend_from_slice(b"RIFF\0\0\0\0WAVEfmt ");
        h.extend_from_slice(&16u32.to_le_bytes());
        h.extend_from_slice(&3u16.to_le_bytes());
        h.extend_from_slice(&2u16.to_le_bytes());
        h.extend_from_slice(&rate.to_le_bytes());
        h.extend_from_slice(&(rate * 8).to_le_bytes());
        h.extend_from_slice(&8u16.to_le_bytes());
        h.extend_from_slice(&32u16.to_le_bytes());
        h.extend_from_slice(b"data\0\0\0\0");
        out.write_all(&h).at(path)?;
        Ok(Self {
            path: path.to_path_buf(),
            out,
            frames: 0,
            rate,
        })
    }

    fn write(&mut self, left: &[f32], right: &[f32]) -> Result<()> {
        let mut b = Vec::with_capacity(left.len() * 8);
        for (l, r) in left.iter().zip(right) {
            b.extend_from_slice(&l.to_le_bytes());
            b.extend_from_slice(&r.to_le_bytes());
        }
        self.frames += left.len() as u64;
        self.out.write_all(&b).at(&self.path)
    }

    fn finish(mut self) -> Result<u64> {
        let data = self.frames * 8;
        if data + 36 > u32::MAX as u64 {
            return Err(bad(&self.path, "converted file larger than 4 GB"));
        }
        self.out.seek(SeekFrom::Start(4)).at(&self.path)?;
        self.out
            .write_all(&((data + 36) as u32).to_le_bytes())
            .at(&self.path)?;
        self.out.seek(SeekFrom::Start(40)).at(&self.path)?;
        self.out
            .write_all(&(data as u32).to_le_bytes())
            .at(&self.path)?;
        self.out.flush().at(&self.path)?;
        Ok(self.frames)
    }
}

/// Feeds planar stereo blocks at any rate and writes output at the writer's rate.
struct RateConverter {
    resampler: Option<Async<f32>>,
    pending: [Vec<f32>; 2],
    ratio: f64,
    input_frames: u64,
    to_skip: usize,
    writer: FloatWavWriter,
}

impl RateConverter {
    fn new(rate: u32, target: u32, writer: FloatWavWriter) -> Result<Self> {
        let ratio = target as f64 / rate as f64;
        let resampler = if rate == target {
            None
        } else {
            let params = SincInterpolationParameters {
                sinc_len: 256,
                f_cutoff: Some(0.95),
                interpolation: SincInterpolationType::Cubic,
                oversampling_factor: 256,
                window: WindowFunction::BlackmanHarris2,
            };
            Some(
                Async::<f32>::new_sinc(ratio, 1.0, &params, 4096, 2, FixedAsync::Input)
                    .map_err(|e| bad(&writer.path, e))?,
            )
        };
        let to_skip = resampler.as_ref().map_or(0, |r| r.output_delay());
        Ok(Self {
            resampler,
            pending: [Vec::new(), Vec::new()],
            ratio,
            input_frames: 0,
            to_skip,
            writer,
        })
    }

    fn emit(&mut self, mut l: Vec<f32>, mut r: Vec<f32>, limit: Option<u64>) -> Result<()> {
        let skip = self.to_skip.min(l.len());
        self.to_skip -= skip;
        l.drain(..skip);
        r.drain(..skip);
        if let Some(max) = limit {
            let room = max.saturating_sub(self.writer.frames) as usize;
            l.truncate(room);
            r.truncate(room);
        }
        self.writer.write(&l, &r)
    }

    fn push(&mut self, l: &[f32], r: &[f32]) -> Result<()> {
        self.input_frames += l.len() as u64;
        if self.resampler.is_none() {
            return self.writer.write(l, r);
        }
        self.pending[0].extend_from_slice(l);
        self.pending[1].extend_from_slice(r);
        loop {
            let rs = self.resampler.as_mut().unwrap();
            let need = rs.input_frames_next();
            if self.pending[0].len() < need {
                return Ok(());
            }
            let input = SequentialSliceOfVecs::new(&self.pending, 2, need)
                .map_err(|e| bad(&self.writer.path, e))?;
            let out = rs
                .process(&input, None)
                .map_err(|e| bad(&self.writer.path, e))?;
            for p in &mut self.pending {
                p.drain(..need);
            }
            let (ol, or) = split(&out.take_data(), 2, ChannelMap::Both);
            self.emit(ol, or, None)?;
        }
    }

    fn finish(mut self) -> Result<u64> {
        if self.resampler.is_some() {
            let total = (self.input_frames as f64 * self.ratio).round() as u64;
            let rest: Vec<Vec<f32>> = self.pending.iter_mut().map(std::mem::take).collect();
            let input = SequentialSliceOfVecs::new(&rest, 2, rest[0].len())
                .map_err(|e| bad(&self.writer.path, e))?;
            // The leftover input goes in first, then silence to flush the filter.
            let mut indexing = Indexing::new().partial_len(rest[0].len());
            while self.writer.frames < total {
                let rs = self.resampler.as_mut().unwrap();
                let out = rs
                    .process(&input, Some(&indexing))
                    .map_err(|e| bad(&self.writer.path, e))?;
                indexing.partial_len = Some(0);
                let (ol, or) = split(&out.take_data(), 2, ChannelMap::Both);
                if ol.is_empty() && self.to_skip == 0 {
                    break;
                }
                self.emit(ol, or, Some(total))?;
            }
        }
        self.writer.finish()
    }
}

/// Converts any readable audio file to a stereo float WAV at `rate` in `dest`.
/// Returns the number of frames written.
pub fn convert(
    path: &Path,
    pcm: Option<&PcmLayout>,
    map: ChannelMap,
    rate: u32,
    dest: &Path,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<u64> {
    into_cache(dest, |tmp| {
        convert_into(path, pcm, map, rate, tmp, progress)
    })
}

/// Converts a pair of mono WAV or AIFF files to one stereo float WAV at `rate` in `dest`.
pub fn convert_pair(
    left: &Path,
    right: &Path,
    rate: u32,
    dest: &Path,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<u64> {
    into_cache(dest, |tmp| {
        let reader = super::pcm::open_pair(left, right)?;
        let writer = FloatWavWriter::create(tmp, rate)?;
        convert_pcm(reader, writer, progress)
    })
}

/// Writes `dest` through a temporary file, so an interrupted conversion leaves no cache file.
fn into_cache(dest: &Path, f: impl FnOnce(&Path) -> Result<u64>) -> Result<u64> {
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir).at(dir)?;
    }
    let tmp = dest.with_extension("partial");
    match f(&tmp) {
        Ok(frames) => {
            std::fs::rename(&tmp, dest).at(dest)?;
            Ok(frames)
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

fn split(interleaved: &[f32], ch: usize, map: ChannelMap) -> (Vec<f32>, Vec<f32>) {
    let n = interleaved.len() / ch.max(1);
    let mut l = Vec::with_capacity(n);
    let mut r = Vec::with_capacity(n);
    for f in interleaved.chunks(ch) {
        let a = f[0];
        let b = if ch > 1 { f[1] } else { a };
        let (x, y) = match map {
            ChannelMap::Both => (a, b),
            ChannelMap::Left => (a, 0.0),
            ChannelMap::Right => (0.0, a),
        };
        l.push(x);
        r.push(y);
    }
    (l, r)
}

fn convert_pcm(
    mut reader: PcmReader,
    writer: FloatWavWriter,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<u64> {
    let layout = reader.layout().clone();
    let target = writer.rate;
    let mut conv = RateConverter::new(layout.sample_rate, target, writer)?;
    let mut buf = vec![0f32; 2 * 65_536];
    let mut pos = 0;
    while pos < layout.frames {
        let n = (layout.frames - pos).min(65_536) as usize;
        reader.read(pos, &mut buf[..2 * n])?;
        let (l, r) = split(&buf[..2 * n], 2, ChannelMap::Both);
        conv.push(&l, &r)?;
        pos += n as u64;
        if !progress(pos as f32 / layout.frames as f32) {
            return Err(Error::Cancelled);
        }
    }
    conv.finish()
}

fn convert_into(
    path: &Path,
    pcm: Option<&PcmLayout>,
    map: ChannelMap,
    target: u32,
    tmp: &Path,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<u64> {
    let writer = FloatWavWriter::create(tmp, target)?;
    if let Some(layout) = pcm {
        let reader = PcmReader::open(path, layout.clone(), map)?;
        return convert_pcm(reader, writer, progress);
    }

    let (mut format, track) = open_symphonia(path)?;
    let params = audio_params(path, &track)?;
    let rate = params
        .sample_rate
        .ok_or_else(|| bad(path, "unknown sample rate"))?;
    let total = track.num_frames.unwrap_or(0);
    let mut decoder = symphonia::default::get_codecs()
        // symphonia 0.5 never trimmed encoder delay and padding; keep the decoded length as it was.
        .make_audio_decoder(params, &AudioDecoderOptions::default().gapless(false))
        .map_err(|e| bad(path, e))?;
    let mut conv = RateConverter::new(rate, target, writer)?;
    let mut samples: Vec<f32> = Vec::new();
    let mut decoded = 0u64;
    loop {
        let packet = match format.next_packet() {
            Ok(Some(p)) => p,
            Ok(None) => break,
            Err(SymError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(SymError::ResetRequired) => break,
            Err(e) => return Err(bad(path, e)),
        };
        if packet.track_id != track.id {
            continue;
        }
        let audio = match decoder.decode(&packet) {
            Ok(a) => a,
            Err(SymError::DecodeError(_)) => continue,
            Err(e) => return Err(bad(path, e)),
        };
        audio.copy_to_vec_interleaved(&mut samples);
        let (l, r) = split(&samples, audio.spec().channels().count(), map);
        decoded += l.len() as u64;
        conv.push(&l, &r)?;
        if total > 0 && !progress(decoded as f32 / total as f32) {
            return Err(Error::Cancelled);
        }
    }
    conv.finish()
}
