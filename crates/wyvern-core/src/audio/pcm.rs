//! Direct, seekable reading of uncompressed WAV (RIFF, RF64), AIFF/AIFC and raw PCM.

use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use crate::error::IoContext;
use crate::project::ChannelMap;
use crate::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Int,
    Float,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcmLayout {
    pub format: &'static str,
    pub sample_rate: u32,
    pub channels: u16,
    pub bits: u16,
    pub encoding: Encoding,
    pub big_endian: bool,
    pub data_offset: u64,
    pub frames: u64,
}

impl PcmLayout {
    pub fn bytes_per_sample(&self) -> usize {
        self.bits.div_ceil(8) as usize
    }

    pub fn block_align(&self) -> usize {
        self.bytes_per_sample() * self.channels as usize
    }

    /// Raw 16-bit little-endian stereo at 44.1 kHz, as in a DDP's IMAGE.DAT.
    pub fn raw_cd(offset: u64, file_len: u64) -> Self {
        Self {
            format: "CD-DA",
            sample_rate: 44_100,
            channels: 2,
            bits: 16,
            encoding: Encoding::Int,
            big_endian: false,
            data_offset: offset,
            frames: (file_len.saturating_sub(offset)) / 4,
        }
    }
}

fn u16le(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}
fn u32le(b: &[u8]) -> u32 {
    u32::from_le_bytes(b[..4].try_into().unwrap())
}
fn u32be(b: &[u8]) -> u32 {
    u32::from_be_bytes(b[..4].try_into().unwrap())
}

/// IEEE 754 80-bit extended (AIFF sample rate) to f64.
pub fn extended_to_f64(b: &[u8; 10]) -> f64 {
    let sign = if b[0] & 0x80 != 0 { -1.0 } else { 1.0 };
    let exp = (((b[0] & 0x7F) as i32) << 8) | b[1] as i32;
    let mant = u64::from_be_bytes(b[2..10].try_into().unwrap());
    if exp == 0 && mant == 0 {
        return 0.0;
    }
    sign * mant as f64 * 2f64.powi(exp - 16383 - 63)
}

/// f64 to IEEE 754 80-bit extended.
pub fn f64_to_extended(v: f64) -> [u8; 10] {
    let mut out = [0u8; 10];
    if v == 0.0 {
        return out;
    }
    let (sign, v) = if v < 0.0 { (0x8000u16, -v) } else { (0, v) };
    let exp = v.log2().floor() as i32;
    let mant = (v / 2f64.powi(exp - 63)) as u64;
    let e = sign | (exp + 16383) as u16;
    out[..2].copy_from_slice(&e.to_be_bytes());
    out[2..].copy_from_slice(&mant.to_be_bytes());
    out
}

fn bad(path: &Path, reason: impl Into<String>) -> Error {
    Error::Audio {
        path: path.to_path_buf(),
        reason: reason.into(),
    }
}

/// Parses the header of a WAV or AIFF file. Returns `None` for other formats.
pub fn probe(path: &Path) -> Result<Option<PcmLayout>> {
    let mut f = File::open(path).at(path)?;
    let file_len = f.metadata().at(path)?.len();
    let mut head = [0u8; 12];
    if f.read_exact(&mut head).is_err() {
        return Ok(None);
    }
    match &head[0..4] {
        b"RIFF" | b"RF64" if &head[8..12] == b"WAVE" => parse_wav(path, &mut f, file_len).map(Some),
        b"FORM" if &head[8..12] == b"AIFF" || &head[8..12] == b"AIFC" => {
            parse_aiff(path, &mut f, &head[8..12] == b"AIFC", file_len).map(Some)
        }
        _ => Ok(None),
    }
}

fn parse_wav(path: &Path, f: &mut File, file_len: u64) -> Result<PcmLayout> {
    let mut fmt: Option<Vec<u8>> = None;
    let mut ds64_data: Option<u64> = None;
    let mut pos = 12u64;
    loop {
        let mut ch = [0u8; 8];
        f.seek(SeekFrom::Start(pos)).at(path)?;
        if f.read_exact(&mut ch).is_err() {
            return Err(bad(path, "no data chunk"));
        }
        let id = &ch[0..4];
        let mut size = u32le(&ch[4..8]) as u64;
        match id {
            b"ds64" => {
                let mut b = [0u8; 24];
                f.read_exact(&mut b).at(path)?;
                ds64_data = Some(u64::from_le_bytes(b[8..16].try_into().unwrap()));
            }
            b"fmt " => {
                let mut b = vec![0u8; size as usize];
                f.read_exact(&mut b).at(path)?;
                fmt = Some(b);
            }
            b"data" => {
                let fmt = fmt.ok_or_else(|| bad(path, "data before fmt chunk"))?;
                if fmt.len() < 16 {
                    return Err(bad(path, "short fmt chunk"));
                }
                let mut tag = u16le(&fmt[0..2]);
                if tag == 0xFFFE && fmt.len() >= 26 {
                    tag = u16le(&fmt[24..26]);
                }
                let channels = u16le(&fmt[2..4]);
                let sample_rate = u32le(&fmt[4..8]);
                let bits = u16le(&fmt[14..16]);
                let encoding = match (tag, bits) {
                    (1, 8 | 16 | 24 | 32) => Encoding::Int,
                    (3, 32 | 64) => Encoding::Float,
                    _ => {
                        return Err(bad(
                            path,
                            format!("WAV format {tag} with {bits} bits is not supported"),
                        ));
                    }
                };
                if size == 0xFFFF_FFFF {
                    size = ds64_data.unwrap_or(file_len - pos - 8);
                }
                let size = size.min(file_len - pos - 8);
                let layout = PcmLayout {
                    format: "WAV",
                    sample_rate,
                    channels,
                    bits,
                    encoding,
                    big_endian: false,
                    data_offset: pos + 8,
                    frames: 0,
                };
                if channels == 0 || sample_rate == 0 {
                    return Err(bad(path, "no channels or sample rate"));
                }
                let frames = size / layout.block_align() as u64;
                return Ok(PcmLayout { frames, ..layout });
            }
            _ => {}
        }
        pos += 8 + size + (size & 1);
    }
}

fn parse_aiff(path: &Path, f: &mut File, aifc: bool, file_len: u64) -> Result<PcmLayout> {
    let mut comm: Option<Vec<u8>> = None;
    let mut pos = 12u64;
    loop {
        let mut ch = [0u8; 8];
        f.seek(SeekFrom::Start(pos)).at(path)?;
        if f.read_exact(&mut ch).is_err() {
            return Err(bad(path, "no SSND chunk"));
        }
        let size = u32be(&ch[4..8]) as u64;
        match &ch[0..4] {
            b"COMM" => {
                let mut b = vec![0u8; size as usize];
                f.read_exact(&mut b).at(path)?;
                comm = Some(b);
            }
            b"SSND" => {
                let c = comm.ok_or_else(|| bad(path, "SSND before COMM chunk"))?;
                if c.len() < 18 {
                    return Err(bad(path, "short COMM chunk"));
                }
                let channels = u16::from_be_bytes([c[0], c[1]]);
                let frames = u32be(&c[2..6]) as u64;
                let bits = u16::from_be_bytes([c[6], c[7]]);
                let rate = extended_to_f64(c[8..18].try_into().unwrap()).round() as u32;
                let compression = if aifc && c.len() >= 22 {
                    &c[18..22]
                } else {
                    b"NONE"
                };
                let (encoding, big_endian, bits) = match compression {
                    b"NONE" | b"twos" => (Encoding::Int, true, bits),
                    b"sowt" => (Encoding::Int, false, bits),
                    b"fl32" | b"FL32" => (Encoding::Float, true, 32),
                    b"fl64" | b"FL64" => (Encoding::Float, true, 64),
                    other => {
                        return Err(bad(
                            path,
                            format!(
                                "AIFC compression {} is not supported",
                                String::from_utf8_lossy(other)
                            ),
                        ));
                    }
                };
                let mut off = [0u8; 4];
                f.read_exact(&mut off).at(path)?;
                let data_offset = pos + 16 + u32be(&off) as u64;
                let layout = PcmLayout {
                    format: if aifc { "AIFC" } else { "AIFF" },
                    sample_rate: rate,
                    channels,
                    bits,
                    encoding,
                    big_endian,
                    data_offset,
                    frames: 0,
                };
                let avail =
                    file_len.saturating_sub(data_offset) / layout.block_align().max(1) as u64;
                return Ok(PcmLayout {
                    frames: frames.min(avail),
                    ..layout
                });
            }
            _ => {}
        }
        pos += 8 + size + (size & 1);
    }
}

/// Seekable reader producing stereo f32 frames from a PCM file, or from a pair of files whose
/// first channels are left and right.
pub struct PcmReader {
    path: PathBuf,
    file: BufReader<File>,
    layout: PcmLayout,
    map: ChannelMap,
    buf: Vec<u8>,
    position: Option<u64>,
    right: Option<Box<(PcmReader, Vec<f32>)>>,
}

/// Opens two mono files as the left and right channels of one stereo reader.
pub fn open_pair(left: &Path, right: &Path) -> Result<PcmReader> {
    let layout =
        |p: &Path| probe(p)?.ok_or_else(|| bad(p, "only WAV and AIFF files can be paired"));
    let (l, r) = (layout(left)?, layout(right)?);
    if l.sample_rate != r.sample_rate {
        return Err(bad(
            right,
            "the left and right files have different sample rates",
        ));
    }
    let mut reader = PcmReader::open(left, l, ChannelMap::Left)?;
    reader.right = Some(Box::new((
        PcmReader::open(right, r, ChannelMap::Left)?,
        Vec::new(),
    )));
    Ok(reader)
}

impl PcmReader {
    pub fn open(path: &Path, layout: PcmLayout, map: ChannelMap) -> Result<Self> {
        let file = BufReader::with_capacity(1 << 18, File::open(path).at(path)?);
        Ok(Self {
            path: path.to_path_buf(),
            file,
            layout,
            map,
            buf: Vec::new(),
            position: None,
            right: None,
        })
    }

    pub fn layout(&self) -> &PcmLayout {
        &self.layout
    }

    fn sample(&self, b: &[u8]) -> f32 {
        let l = &self.layout;
        let get = |i: usize| b[if l.big_endian { i } else { b.len() - 1 - i }];
        match (l.encoding, l.bits) {
            (Encoding::Int, 8) => (b[0] as f32 - 128.0) / 128.0,
            (Encoding::Int, 16) => i16::from_be_bytes([get(0), get(1)]) as f32 / 32_768.0,
            (Encoding::Int, 24) => {
                let v = i32::from_be_bytes([get(0), get(1), get(2), 0]) >> 8;
                v as f32 / 8_388_608.0
            }
            (Encoding::Int, _) => {
                i32::from_be_bytes([get(0), get(1), get(2), get(3)]) as f32 / 2_147_483_648.0
            }
            (Encoding::Float, 32) => f32::from_be_bytes([get(0), get(1), get(2), get(3)]),
            (Encoding::Float, _) => f64::from_be_bytes([
                get(0),
                get(1),
                get(2),
                get(3),
                get(4),
                get(5),
                get(6),
                get(7),
            ]) as f32,
        }
    }

    /// Fills `out` (interleaved stereo) from frame `start`; frames past the end are silent.
    pub fn read(&mut self, start: u64, out: &mut [f32]) -> Result<()> {
        self.read_own(start, out)?;
        if let Some(pair) = self.right.as_deref_mut() {
            let (reader, buf) = pair;
            buf.resize(out.len(), 0.0);
            reader.read_own(start, buf)?;
            for (o, r) in out.chunks_mut(2).zip(buf.chunks(2)) {
                o[1] = r[0];
            }
        }
        Ok(())
    }

    fn read_own(&mut self, start: u64, out: &mut [f32]) -> Result<()> {
        let frames = out.len() / 2;
        out.fill(0.0);
        if start >= self.layout.frames {
            return Ok(());
        }
        let n = (frames as u64).min(self.layout.frames - start) as usize;
        let ba = self.layout.block_align();
        let bps = self.layout.bytes_per_sample();
        if self.position != Some(start) {
            let at = self.layout.data_offset + start * ba as u64;
            self.file.seek(SeekFrom::Start(at)).at(&self.path)?;
        }
        self.buf.resize(n * ba, 0);
        let mut buf = std::mem::take(&mut self.buf);
        self.file.read_exact(&mut buf).at(&self.path)?;
        self.position = Some(start + n as u64);
        let ch = self.layout.channels as usize;
        for i in 0..n {
            let frame = &buf[i * ba..(i + 1) * ba];
            let a = self.sample(&frame[..bps]);
            let b = if ch > 1 {
                self.sample(&frame[bps..2 * bps])
            } else {
                a
            };
            let (l, r) = match (self.map, ch) {
                (ChannelMap::Both, _) => (a, b),
                (ChannelMap::Left, _) => (a, 0.0),
                (ChannelMap::Right, _) => (0.0, a),
            };
            out[2 * i] = l;
            out[2 * i + 1] = r;
        }
        self.buf = buf;
        Ok(())
    }
}
