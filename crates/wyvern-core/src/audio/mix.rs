//! Mixing clips to the CD timeline and quantising to 16-bit.

use std::collections::HashMap;

use super::pcm::PcmReader;
use super::render::Render;
use crate::ddp::SampleSource;
use crate::fade::FadeShape;
use crate::msf::{SAMPLE_RATE, to_rate};
use crate::project::{Clip, Fade, Project};
use crate::{Error, Result};

pub fn db_to_gain(db: f64) -> f64 {
    if db == 0.0 {
        1.0
    } else {
        10f64.powf(db / 20.0)
    }
}

#[derive(Clone)]
struct MixClip {
    source: u64,
    position: u64,
    offset: u64,
    length: u64,
    gain: f32,
    fade_in: Fade,
    fade_out: Fade,
    in_shape: FadeShape,
    out_shape: FadeShape,
}

impl MixClip {
    fn from(c: &Clip) -> Self {
        Self {
            source: c.source,
            position: c.position,
            offset: c.offset,
            length: c.length,
            gain: db_to_gain(c.gain_db) as f32,
            fade_in: c.fade_in.clone(),
            fade_out: c.fade_out.clone(),
            in_shape: FadeShape::new(&c.fade_in),
            out_shape: FadeShape::new(&c.fade_out),
        }
    }

    /// Gain envelope at sample `i` of the clip.
    fn envelope(&self, i: u64) -> f32 {
        let mut g = self.gain as f64;
        if i < self.fade_in.length {
            g *= self.in_shape.gain(i as f64 / self.fade_in.length as f64);
        }
        let from_end = self.length - i;
        if from_end <= self.fade_out.length {
            g *= self
                .out_shape
                .gain(from_end as f64 / (self.fade_out.length + 1) as f64);
        }
        g as f32
    }

    fn has_envelope(&self) -> bool {
        self.fade_in.length > 0 || self.fade_out.length > 0
    }
}

/// Renders the audible clips of a project at any position, in samples at the project rate.
pub struct Mixer {
    /// Timeline sample of the project's 00:00:00, added to every render position.
    origin: u64,
    clips: Vec<MixClip>,
    readers: HashMap<u64, PcmReader>,
    scratch: Vec<f32>,
    rate: u32,
}

impl Mixer {
    pub fn new(project: &Project) -> Result<Self> {
        let rate = project.rate();
        let mut clips: Vec<MixClip> = project.audible_clips().map(MixClip::from).collect();
        if rate != SAMPLE_RATE {
            clips.iter_mut().for_each(|c| c.convert_to(rate));
        }
        clips.sort_by_key(|c| c.position);
        let mut readers = HashMap::new();
        for c in &clips {
            if let std::collections::hash_map::Entry::Vacant(e) = readers.entry(c.source)
                && let Some(s) = project.source(c.source)
            {
                let reader = super::open(s)?;
                if reader.layout().sample_rate != rate {
                    return Err(Error::Audio {
                        path: s.path.clone(),
                        reason: format!(
                            "the audio is at {} Hz but the project runs at {rate} Hz; open the \
                             project again to convert it",
                            reader.layout().sample_rate
                        ),
                    });
                }
                e.insert(reader);
            }
        }
        Ok(Self {
            origin: to_rate(crate::msf::frames_to_samples(project.origin), rate),
            clips,
            readers,
            scratch: Vec::new(),
            rate,
        })
    }

    /// Sample rate of the positions `render` takes and the audio it returns.
    pub fn rate(&self) -> u32 {
        self.rate
    }

    /// Mixes interleaved stereo for samples `start..start + out.len() / 2` at the mixer's rate.
    pub fn render(&mut self, start: u64, out: &mut [f32]) -> Result<()> {
        out.fill(0.0);
        let start = start + self.origin;
        let frames = (out.len() / 2) as u64;
        let end = start + frames;
        for c in &self.clips {
            if c.position >= end {
                break;
            }
            let c_end = c.position + c.length;
            if c_end <= start {
                continue;
            }
            let Some(reader) = self.readers.get_mut(&c.source) else {
                continue;
            };
            let from = start.max(c.position);
            let to = end.min(c_end);
            let n = (to - from) as usize;
            self.scratch.resize(n * 2, 0.0);
            reader.read(c.offset + (from - c.position), &mut self.scratch)?;
            let base = ((from - start) * 2) as usize;
            if c.has_envelope() {
                for k in 0..n {
                    let g = c.envelope(from - c.position + k as u64);
                    out[base + 2 * k] += self.scratch[2 * k] * g;
                    out[base + 2 * k + 1] += self.scratch[2 * k + 1] * g;
                }
            } else if c.gain == 1.0 {
                for (o, s) in out[base..base + 2 * n].iter_mut().zip(&self.scratch) {
                    *o += *s;
                }
            } else {
                for (o, s) in out[base..base + 2 * n].iter_mut().zip(&self.scratch) {
                    *o += *s * c.gain;
                }
            }
        }
        Ok(())
    }
}

impl MixClip {
    /// Moves a clip from timeline units to samples at `rate`. Ends are converted rather than
    /// lengths, so clips that touch on the timeline still touch.
    fn convert_to(&mut self, rate: u32) {
        let end = to_rate(self.position + self.length, rate);
        self.position = to_rate(self.position, rate);
        self.length = end - self.position;
        self.offset = to_rate(self.offset, rate);
        self.fade_in.length = to_rate(self.fade_in.length, rate);
        self.fade_out.length = to_rate(self.fade_out.length, rate);
    }
}

/// Converts float samples to integers with TPDF dither. Samples that are already exact at
/// the target depth (untouched 16-bit audio, digital silence) pass through unchanged.
pub struct Quantizer {
    scale: f32,
    max: f32,
    state: u64,
    pub dither: bool,
}

impl Quantizer {
    pub fn new(bits: u32) -> Self {
        let scale = (1u64 << (bits - 1)) as f32;
        Self {
            scale,
            max: scale - 1.0,
            state: 0x9E37_79B9_7F4A_7C15,
            dither: true,
        }
    }

    fn uniform(&mut self) -> f32 {
        // xorshift64*
        self.state ^= self.state >> 12;
        self.state ^= self.state << 25;
        self.state ^= self.state >> 27;
        let v = self.state.wrapping_mul(0x2545_F491_4F6C_DD1D);
        (v >> 40) as f32 / (1u64 << 24) as f32 - 0.5
    }

    pub fn quantize(&mut self, x: f32) -> i32 {
        let v = x * self.scale;
        let q = if !self.dither || v == v.round() {
            v.round()
        } else {
            (v + self.uniform() + self.uniform()).round()
        };
        q.clamp(-self.scale, self.max) as i32
    }
}

/// Sequential 16-bit source for the DDP writer: the project mix from timeline sample 0, at
/// 44.1 kHz whatever the project rate.
pub struct ProjectSource {
    render: Render,
    quantizer: Quantizer,
    buf: Vec<f32>,
}

impl ProjectSource {
    pub fn new(project: &Project) -> Result<Self> {
        let mut quantizer = Quantizer::new(16);
        quantizer.dither = project.settings.ddp_dither;
        Ok(Self {
            render: Render::new(project, 0, SAMPLE_RATE)?,
            quantizer,
            buf: Vec::new(),
        })
    }
}

impl SampleSource for ProjectSource {
    fn read(&mut self, out: &mut [i16]) -> Result<()> {
        self.buf.resize(out.len(), 0.0);
        self.render.read(&mut self.buf)?;
        for (o, s) in out.iter_mut().zip(&self.buf) {
            *o = self.quantizer.quantize(*s) as i16;
        }
        Ok(())
    }
}
