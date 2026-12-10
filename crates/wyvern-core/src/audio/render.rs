//! The project mix as a stream at any output rate, resampled from the project rate with the
//! same sinc filter used for conversion.

use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{
    Async, FixedAsync, Resampler, SincInterpolationParameters, SincInterpolationType,
    WindowFunction,
};

use super::mix::Mixer;
use crate::msf::to_rate;
use crate::project::Project;
use crate::{Error, Result};

/// Input frames the resampler takes at a time.
const CHUNK: usize = 16_384;

pub fn sinc_parameters() -> SincInterpolationParameters {
    SincInterpolationParameters {
        sinc_len: 256,
        f_cutoff: Some(0.95),
        interpolation: SincInterpolationType::Cubic,
        oversampling_factor: 256,
        window: WindowFunction::BlackmanHarris2,
    }
}

fn bad(e: impl ToString) -> Error {
    Error::Project(format!("resampler: {}", e.to_string()))
}

/// Sequential reader of the mix from a timeline position, at `rate`.
pub struct Render {
    mixer: Mixer,
    resampler: Option<Async<f32>>,
    /// Next sample the mixer renders, at the project rate.
    position: u64,
    /// Output samples still to drop: filter delay and the run-in.
    skip: u64,
    input: Vec<f32>,
    output: Vec<f32>,
    taken: usize,
}

impl Render {
    pub fn new(project: &Project, start: u64, rate: u32) -> Result<Self> {
        let mixer = Mixer::new(project)?;
        let from = mixer.rate();
        let start = to_rate(start, from);
        if from == rate {
            return Ok(Self {
                mixer,
                resampler: None,
                position: start,
                skip: 0,
                input: Vec::new(),
                output: Vec::new(),
                taken: 0,
            });
        }
        let resampler = Async::<f32>::new_sinc(
            rate as f64 / from as f64,
            1.0,
            &sinc_parameters(),
            CHUNK,
            2,
            FixedAsync::Input,
        )
        .map_err(bad)?;
        // Start one CD frame early so the filter settles on real audio; past the end the mixer
        // returns silence, so reading on always completes the output.
        let pre = start.min(from as u64 / 75);
        Ok(Self {
            skip: resampler.output_delay() as u64 + pre * rate as u64 / from as u64,
            resampler: Some(resampler),
            mixer,
            position: start - pre,
            input: Vec::new(),
            output: Vec::new(),
            taken: 0,
        })
    }

    /// Fills `out` with the next interleaved stereo frames.
    pub fn read(&mut self, out: &mut [f32]) -> Result<()> {
        let Some(rs) = self.resampler.as_mut() else {
            self.mixer.render(self.position, out)?;
            self.position += (out.len() / 2) as u64;
            return Ok(());
        };
        let mut filled = 0;
        while filled < out.len() {
            if self.taken < self.output.len() {
                let n = (self.output.len() - self.taken).min(out.len() - filled);
                out[filled..filled + n].copy_from_slice(&self.output[self.taken..self.taken + n]);
                self.taken += n;
                filled += n;
                continue;
            }
            let need = rs.input_frames_next();
            self.input.resize(2 * need, 0.0);
            self.mixer.render(self.position, &mut self.input)?;
            self.position += need as u64;
            let input = InterleavedSlice::new(&self.input, 2, need).map_err(bad)?;
            self.output = rs.process(&input, None).map_err(bad)?.take_data();
            let frames = self.output.len() as u64 / 2;
            let drop = self.skip.min(frames);
            self.skip -= drop;
            self.taken = 2 * drop as usize;
        }
        Ok(())
    }
}
