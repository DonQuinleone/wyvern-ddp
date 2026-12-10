//! Playback: a render thread mixes the project ahead of time into a ring buffer, the audio
//! callback plays it, and a meter thread measures what was actually played.
//!
//! The engine runs at the project rate: positions inside it are samples at that rate and are
//! converted to timeline units (1/44 100 s) at the edges. The device is opened at the project
//! rate when it supports it; otherwise the render thread resamples to the device rate.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{
    Async, FixedAsync, Resampler, SincInterpolationParameters, SincInterpolationType,
    WindowFunction,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use wyvern_core::audio::mix::Mixer;
use wyvern_core::msf::{SAMPLE_RATE, from_rate, to_rate};
use wyvern_core::project::{PROJECT_RATES, Project};

const BLOCK: usize = 1024;
const MAX_RATE: usize = PROJECT_RATES[PROJECT_RATES.len() - 1] as usize;
/// Room for the queue target plus one resampled block at the largest rate ratio.
const RING: usize = MAX_RATE * 2;

#[derive(Default)]
struct Transport {
    playing: bool,
    /// Next sample the render thread will produce.
    render_pos: u64,
    stop_at: Option<u64>,
    loop_range: Option<(u64, u64)>,
}

struct Shared {
    mixer: Mutex<Option<Mixer>>,
    transport: Mutex<Transport>,
    /// Sample at the speaker.
    played: AtomicU64,
    playing: AtomicBool,
    /// Bumped on every seek; the callback drops queued audio from older generations.
    generation: AtomicU64,
    volume: AtomicU32,
    loop_start: AtomicU64,
    loop_len: AtomicU64,
    /// Project rate: the rate of every position above.
    rate: AtomicU32,
    /// Rate the device was opened at.
    device_rate: AtomicU32,
    error: Mutex<Option<String>>,
}

#[derive(Serialize, Clone)]
pub struct Meters {
    pub position: u64,
    pub playing: bool,
    pub peak: [f32; 2],
    pub true_peak: [f32; 2],
    pub momentary: f64,
    pub short_term: f64,
    pub integrated: f64,
    pub range: f64,
    pub max_true_peak: f32,
    pub correlation: f32,
    /// Interleaved (side, mid) pairs for the goniometer.
    pub scope: Vec<f32>,
}

#[derive(Clone, PartialEq)]
struct Output {
    device: Option<String>,
    /// Project rate, which the device is opened at when it can be.
    rate: u32,
    /// Open the device at its own default rate instead, resampling to it.
    device_rate: bool,
    /// Frames per callback; None leaves it to the device.
    buffer: Option<u32>,
}

pub struct Player {
    shared: Arc<Shared>,
    device_tx: mpsc::Sender<Output>,
    output: Mutex<Output>,
    /// Loop range in timeline units, kept to convert again when the rate changes.
    loop_range: Mutex<Option<(u64, u64)>>,
    reset_loudness: Arc<AtomicBool>,
    /// Whether integrated loudness, loudness range and the true-peak maximum restart on play.
    reset_on_play: AtomicBool,
}

impl Player {
    pub fn start(app: AppHandle) -> Self {
        let shared = Arc::new(Shared {
            mixer: Mutex::new(None),
            transport: Mutex::new(Transport::default()),
            played: AtomicU64::new(0),
            playing: AtomicBool::new(false),
            generation: AtomicU64::new(0),
            volume: AtomicU32::new(1f32.to_bits()),
            loop_start: AtomicU64::new(0),
            loop_len: AtomicU64::new(0),
            rate: AtomicU32::new(SAMPLE_RATE),
            device_rate: AtomicU32::new(SAMPLE_RATE),
            error: Mutex::new(None),
        });
        let (audio_tx, audio_rx) = rtrb::RingBuffer::<f32>::new(RING);
        let (meter_tx, meter_rx) = rtrb::RingBuffer::<f32>::new(RING);
        let reset_loudness = Arc::new(AtomicBool::new(true));

        let s = shared.clone();
        thread::Builder::new()
            .name("render".into())
            .spawn(move || render_thread(s, audio_tx))
            .unwrap();

        let output = Output {
            device: None,
            rate: SAMPLE_RATE,
            device_rate: false,
            buffer: None,
        };
        let (device_tx, device_rx) = mpsc::channel::<Output>();
        let _ = device_tx.send(output.clone());
        let s = shared.clone();
        thread::Builder::new()
            .name("audio-device".into())
            .spawn(move || device_thread(s, audio_rx, meter_tx, device_rx))
            .unwrap();

        let s = shared.clone();
        let reset = reset_loudness.clone();
        thread::Builder::new()
            .name("meters".into())
            .spawn(move || meter_thread(s, meter_rx, app, reset))
            .unwrap();

        Self {
            shared,
            device_tx,
            output: Mutex::new(output),
            loop_range: Mutex::new(None),
            reset_loudness,
            reset_on_play: AtomicBool::new(true),
        }
    }

    fn rate(&self) -> u32 {
        self.shared.rate.load(Ordering::Relaxed)
    }

    pub fn set_project(&self, project: &Project) -> Result<(), String> {
        let mixer = Mixer::new(project).map_err(|e| e.to_string())?;
        let rate = mixer.rate();
        if rate != self.rate() {
            self.change_rate(rate);
        }
        *self.shared.mixer.lock().unwrap() = Some(mixer);
        // Re-render from the speaker position so edits are heard at once.
        if self.shared.playing.load(Ordering::Relaxed) {
            self.seek(self.position().0);
        }
        Ok(())
    }

    /// Stops, moves every position to the new rate and reopens the device at it.
    fn change_rate(&self, rate: u32) {
        let position = self.position().0;
        self.stop();
        self.shared.rate.store(rate, Ordering::Relaxed);
        self.seek(position);
        let range = *self.loop_range.lock().unwrap();
        self.set_loop(range);
        let mut out = self.output.lock().unwrap();
        out.rate = rate;
        let _ = self.device_tx.send(out.clone());
    }

    pub fn play(&self, from: u64, stop_at: Option<u64>) {
        let rate = self.rate();
        {
            let mut t = self.shared.transport.lock().unwrap();
            t.playing = true;
            t.stop_at = stop_at.map(|s| to_rate(s, rate));
        }
        if self.reset_on_play.load(Ordering::Relaxed) {
            self.reset_meters();
        }
        self.seek(from);
        self.shared.playing.store(true, Ordering::Relaxed);
    }

    pub fn stop(&self) {
        self.shared.transport.lock().unwrap().playing = false;
        self.shared.playing.store(false, Ordering::Relaxed);
        self.shared.generation.fetch_add(1, Ordering::AcqRel);
    }

    pub fn seek(&self, pos: u64) {
        let pos = to_rate(pos, self.rate());
        let mut t = self.shared.transport.lock().unwrap();
        t.render_pos = pos;
        self.shared.played.store(pos, Ordering::Relaxed);
        self.shared.generation.fetch_add(1, Ordering::AcqRel);
    }

    pub fn set_loop(&self, range: Option<(u64, u64)>) {
        let range = range.filter(|(a, b)| b > a);
        *self.loop_range.lock().unwrap() = range;
        let rate = self.rate();
        let mut t = self.shared.transport.lock().unwrap();
        t.loop_range = range.map(|(a, b)| (to_rate(a, rate), to_rate(b, rate)));
        let (s, l) = t.loop_range.map_or((0, 0), |(a, b)| (a, b - a));
        self.shared.loop_start.store(s, Ordering::Relaxed);
        self.shared.loop_len.store(l, Ordering::Relaxed);
    }

    pub fn reset_meters(&self) {
        self.reset_loudness.store(true, Ordering::Relaxed);
    }

    pub fn set_reset_on_play(&self, on: bool) {
        self.reset_on_play.store(on, Ordering::Relaxed);
    }

    pub fn set_volume(&self, gain: f32) {
        self.shared.volume.store(gain.to_bits(), Ordering::Relaxed);
    }

    pub fn set_device(&self, name: Option<String>) {
        let mut out = self.output.lock().unwrap();
        out.device = name;
        let _ = self.device_tx.send(out.clone());
    }

    /// Chooses the device rate (project or device default) and buffer size, reopening the device
    /// when they change.
    pub fn set_output_options(&self, device_rate: bool, buffer: Option<u32>) {
        let mut out = self.output.lock().unwrap();
        let next = Output {
            device_rate,
            buffer,
            ..out.clone()
        };
        if *out != next {
            *out = next;
            let _ = self.device_tx.send(out.clone());
        }
    }

    /// Speaker position in timeline units, and whether playback is running.
    pub fn position(&self) -> (u64, bool) {
        (
            from_rate(self.shared.played.load(Ordering::Relaxed), self.rate()),
            self.shared.playing.load(Ordering::Relaxed),
        )
    }

    pub fn error(&self) -> Option<String> {
        self.shared.error.lock().unwrap().clone()
    }

    pub fn devices() -> Vec<String> {
        cpal::default_host()
            .output_devices()
            .map(|d| d.filter_map(|d| device_name(&d)).collect())
            .unwrap_or_default()
    }
}

/// Converts the rendered stream from the project rate to the device rate.
struct RateAdapter {
    from: u32,
    to: u32,
    resampler: Async<f32>,
    pending: Vec<f32>,
    skip: usize,
}

impl RateAdapter {
    fn new(from: u32, to: u32) -> Option<Self> {
        // Lighter than the export filter: this only feeds the monitors.
        let params = SincInterpolationParameters {
            sinc_len: 128,
            f_cutoff: Some(0.95),
            interpolation: SincInterpolationType::Linear,
            oversampling_factor: 256,
            window: WindowFunction::BlackmanHarris2,
        };
        let resampler = Async::<f32>::new_sinc(
            to as f64 / from as f64,
            1.0,
            &params,
            BLOCK,
            2,
            FixedAsync::Input,
        )
        .ok()?;
        Some(Self {
            from,
            to,
            skip: resampler.output_delay(),
            resampler,
            pending: Vec::new(),
        })
    }

    fn reset(&mut self) {
        self.resampler.reset();
        self.pending.clear();
        self.skip = self.resampler.output_delay();
    }

    /// Adds interleaved input and returns whatever output is ready.
    fn process(&mut self, input: &[f32], out: &mut Vec<f32>) {
        out.clear();
        self.pending.extend_from_slice(input);
        loop {
            let need = self.resampler.input_frames_next();
            if self.pending.len() < 2 * need {
                return;
            }
            let Ok(slice) = InterleavedSlice::new(&self.pending[..2 * need], 2, need) else {
                return;
            };
            let Ok(res) = self.resampler.process(&slice, None) else {
                return;
            };
            let res = res.take_data();
            self.pending.drain(..2 * need);
            let frames = res.len() / 2;
            let drop = self.skip.min(frames);
            self.skip -= drop;
            out.extend_from_slice(&res[2 * drop..]);
        }
    }
}

fn render_thread(s: Arc<Shared>, mut tx: rtrb::Producer<f32>) {
    let mut buf = vec![0f32; BLOCK * 2];
    let mut converted = Vec::new();
    let mut adapter: Option<RateAdapter> = None;
    let mut adapter_generation = u64::MAX;
    loop {
        let device_rate = s.device_rate.load(Ordering::Relaxed);
        // About 0.2 s queued at the device rate.
        let target = device_rate as usize / 5 * 2;
        let queued = RING - tx.slots();
        if !s.playing.load(Ordering::Relaxed) || queued >= target {
            thread::sleep(Duration::from_millis(3));
            continue;
        }
        let generation = s.generation.load(Ordering::Acquire);
        let (pos, n) = {
            let mut t = s.transport.lock().unwrap();
            if !t.playing {
                continue;
            }
            let mut n = BLOCK as u64;
            if let Some((a, b)) = t.loop_range {
                if t.render_pos >= b || t.render_pos < a {
                    t.render_pos = a;
                }
                n = n.min(b - t.render_pos);
            } else if let Some(stop) = t.stop_at {
                if t.render_pos >= stop {
                    t.playing = false;
                    drop(t);
                    // Let the queued audio drain before reporting the stop.
                    thread::sleep(Duration::from_millis(250));
                    s.playing.store(false, Ordering::Relaxed);
                    continue;
                }
                n = n.min(stop - t.render_pos);
            }
            let pos = t.render_pos;
            t.render_pos = pos + n;
            (pos, n as usize)
        };
        let out = &mut buf[..n * 2];
        let rendered = match s.mixer.lock().unwrap().as_mut() {
            Some(m) => m.render(pos, out),
            None => {
                out.fill(0.0);
                Ok(())
            }
        };
        if let Err(e) = rendered {
            *s.error.lock().unwrap() = Some(e.to_string());
            out.fill(0.0);
        }
        let rate = s.rate.load(Ordering::Relaxed);
        let out: &[f32] = if rate == device_rate {
            out
        } else {
            if adapter
                .as_ref()
                .is_none_or(|a| a.from != rate || a.to != device_rate)
            {
                adapter = RateAdapter::new(rate, device_rate);
            }
            let Some(a) = adapter.as_mut() else {
                *s.error.lock().unwrap() = Some("playback could not be resampled".into());
                thread::sleep(Duration::from_millis(50));
                continue;
            };
            if adapter_generation != generation {
                a.reset();
                adapter_generation = generation;
            }
            a.process(out, &mut converted);
            &converted
        };
        // A seek during rendering makes this block stale.
        if s.generation.load(Ordering::Acquire) != generation {
            continue;
        }
        if let Ok(mut chunk) = tx.write_chunk(out.len()) {
            let (a, b) = chunk.as_mut_slices();
            let al = a.len();
            a.copy_from_slice(&out[..al]);
            b.copy_from_slice(&out[al..]);
            chunk.commit_all();
        }
    }
}

fn device_name(device: &cpal::Device) -> Option<String> {
    device.description().ok().map(|d| d.name().to_owned())
}

/// A stereo float output at `rate` if the device has one, else at the device's own rate, with the
/// buffer sizes it allows. With `device_rate` the device's own rate comes first.
fn pick_config(
    device: &cpal::Device,
    rate: u32,
    device_rate: bool,
) -> Option<(cpal::StreamConfig, cpal::SupportedBufferSize)> {
    let at = |rate: u32| -> Option<(cpal::StreamConfig, cpal::SupportedBufferSize)> {
        let mut best = None;
        for c in device.supported_output_configs().ok()? {
            if c.channels() < 2 || c.sample_format() != cpal::SampleFormat::F32 {
                continue;
            }
            if let Some(c) = c.try_with_sample_rate(rate) {
                let found = (c.config(), *c.buffer_size());
                if found.0.channels == 2 {
                    return Some(found);
                }
                best.get_or_insert(found);
            }
        }
        best
    };
    let own = device.default_output_config().ok().map(|c| c.sample_rate());
    let first = if device_rate {
        own.unwrap_or(rate)
    } else {
        rate
    };
    at(first)
        .or_else(|| at(own?))
        .or_else(|| at(SAMPLE_RATE))
        .or_else(|| at(48_000))
}

/// The buffer size to ask for: the chosen one when the device's range allows it or is unknown.
fn buffer_size(wanted: Option<u32>, supported: cpal::SupportedBufferSize) -> cpal::BufferSize {
    match (wanted, supported) {
        (Some(n), cpal::SupportedBufferSize::Range { min, max }) if (min..=max).contains(&n) => {
            cpal::BufferSize::Fixed(n)
        }
        (Some(n), cpal::SupportedBufferSize::Unknown) => cpal::BufferSize::Fixed(n),
        _ => cpal::BufferSize::Default,
    }
}

type Queues = Arc<Mutex<(rtrb::Consumer<f32>, rtrb::Producer<f32>)>>;

fn open_stream(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    s: &Arc<Shared>,
    state: &Queues,
) -> Result<cpal::Stream, cpal::Error> {
    let channels = config.channels as usize;
    let device_rate = config.sample_rate;
    let s2 = s.clone();
    let st = state.clone();
    let mut seen_generation = u64::MAX;
    let mut scratch = Vec::new();
    // Device frames not yet counted as a whole project-rate sample.
    let mut remainder = 0u64;
    device.build_output_stream(
        config,
        move |data: &mut [f32], _| {
            let mut guard = st.lock().unwrap();
            let (rx, meter_tx) = &mut *guard;
            let frames = data.len() / channels;
            let generation = s2.generation.load(Ordering::Acquire);
            if generation != seen_generation {
                // Drop audio rendered before the seek.
                let n = rx.slots();
                if let Ok(c) = rx.read_chunk(n) {
                    c.commit_all();
                }
                seen_generation = generation;
                remainder = 0;
            }
            scratch.resize(frames * 2, 0.0);
            let playing = s2.playing.load(Ordering::Relaxed);
            let got = if playing {
                rx.slots().min(frames * 2) & !1
            } else {
                0
            };
            if got > 0 {
                let c = rx.read_chunk(got).unwrap();
                let (a, b) = c.as_slices();
                scratch[..a.len()].copy_from_slice(a);
                scratch[a.len()..got].copy_from_slice(b);
                c.commit_all();
            }
            scratch[got..].fill(0.0);
            let vol = f32::from_bits(s2.volume.load(Ordering::Relaxed));
            for (f, frame) in data.chunks_mut(channels).enumerate() {
                frame[0] = scratch[2 * f] * vol;
                frame[1] = scratch[2 * f + 1] * vol;
                for x in frame.iter_mut().skip(2) {
                    *x = 0.0;
                }
            }
            if got > 0 {
                let rate = s2.rate.load(Ordering::Relaxed) as u64;
                let scaled = got as u64 / 2 * rate + remainder;
                remainder = scaled % device_rate as u64;
                let played = scaled / device_rate as u64;
                let mut pos = s2.played.load(Ordering::Relaxed) + played;
                let len = s2.loop_len.load(Ordering::Relaxed);
                let start = s2.loop_start.load(Ordering::Relaxed);
                if len > 0 && pos >= start + len {
                    pos = start + (pos - start) % len;
                }
                s2.played.store(pos, Ordering::Relaxed);
                if let Ok(mut c) = meter_tx.write_chunk(got.min(meter_tx.slots())) {
                    let (a, b) = c.as_mut_slices();
                    let al = a.len();
                    a.copy_from_slice(&scratch[..al]);
                    let bl = b.len();
                    b.copy_from_slice(&scratch[al..al + bl]);
                    c.commit_all();
                }
            }
        },
        |e| eprintln!("audio stream error: {e}"),
        None,
    )
}

fn device_thread(
    s: Arc<Shared>,
    rx: rtrb::Consumer<f32>,
    meter_tx: rtrb::Producer<f32>,
    device_rx: mpsc::Receiver<Output>,
) {
    let host = cpal::default_host();
    let state: Queues = Arc::new(Mutex::new((rx, meter_tx)));
    let Ok(mut wanted) = device_rx.recv() else {
        return;
    };
    loop {
        let device = match &wanted.device {
            Some(name) => host
                .output_devices()
                .ok()
                .and_then(|mut d| d.find(|d| device_name(d).as_ref() == Some(name)))
                .or_else(|| host.default_output_device()),
            None => host.default_output_device(),
        };
        let stream = device.and_then(|device| {
            let Some((mut config, sizes)) = pick_config(&device, wanted.rate, wanted.device_rate)
            else {
                *s.error.lock().unwrap() =
                    Some("the audio device does not support stereo playback".into());
                return None;
            };
            config.buffer_size = buffer_size(wanted.buffer, sizes);
            s.device_rate.store(config.sample_rate, Ordering::Relaxed);
            let stream = open_stream(&device, config, &s, &state)
                .or_else(|e| {
                    // The device may refuse a fixed buffer size it did not report.
                    if config.buffer_size == cpal::BufferSize::Default {
                        return Err(e);
                    }
                    config.buffer_size = cpal::BufferSize::Default;
                    open_stream(&device, config, &s, &state)
                })
                .ok()?;
            stream.play().ok()?;
            *s.error.lock().unwrap() = None;
            Some(stream)
        });
        if stream.is_none() && s.error.lock().unwrap().is_none() {
            *s.error.lock().unwrap() = Some("no audio output device".into());
        }
        match device_rx.recv() {
            Ok(next) => {
                drop(stream);
                wanted = next;
            }
            Err(_) => return,
        }
    }
}

fn meter_thread(
    s: Arc<Shared>,
    mut rx: rtrb::Consumer<f32>,
    app: AppHandle,
    reset: Arc<AtomicBool>,
) {
    use ebur128::{EbuR128, Mode};
    let mode = Mode::M | Mode::S | Mode::I | Mode::LRA | Mode::TRUE_PEAK | Mode::SAMPLE_PEAK;
    // The meters measure what reaches the device, at the device rate.
    let mut rate = s.device_rate.load(Ordering::Relaxed);
    let mut ebu = EbuR128::new(2, rate, mode).unwrap();
    let mut buf = Vec::new();
    let mut max_tp = 0f32;
    let mut last = Instant::now();
    let mut peak = [0f32; 2];
    let mut tpeak = [0f32; 2];
    let (mut sxy, mut sxx, mut syy) = (0f64, 0f64, 0f64);
    let mut scope = Vec::new();
    loop {
        let device_rate = s.device_rate.load(Ordering::Relaxed);
        if reset.swap(false, Ordering::Relaxed) || device_rate != rate {
            rate = device_rate;
            ebu = EbuR128::new(2, rate, mode).unwrap();
            max_tp = 0.0;
        }
        let n = rx.slots() & !1;
        if n > 0 {
            let c = rx.read_chunk(n).unwrap();
            let (a, b) = c.as_slices();
            buf.clear();
            buf.extend_from_slice(a);
            buf.extend_from_slice(b);
            c.commit_all();
            let _ = ebu.add_frames_f32(&buf);
            for (ch, peak) in tpeak.iter_mut().enumerate() {
                *peak = peak.max(ebu.prev_true_peak(ch as u32).unwrap_or(0.0) as f32);
            }
            let step = (buf.len() / 2 / 128).max(1);
            for (i, f) in buf.chunks(2).enumerate() {
                peak[0] = peak[0].max(f[0].abs());
                peak[1] = peak[1].max(f[1].abs());
                sxy += (f[0] * f[1]) as f64;
                sxx += (f[0] * f[0]) as f64;
                syy += (f[1] * f[1]) as f64;
                if i % step == 0 && scope.len() < 512 {
                    scope.push((f[1] - f[0]) * std::f32::consts::FRAC_1_SQRT_2);
                    scope.push((f[0] + f[1]) * std::f32::consts::FRAC_1_SQRT_2);
                }
            }
        }
        if last.elapsed() >= Duration::from_millis(33) {
            last = Instant::now();
            let playing = s.playing.load(Ordering::Relaxed);
            max_tp = max_tp.max(tpeak[0]).max(tpeak[1]);
            let corr = if sxx > 1e-9 && syy > 1e-9 {
                (sxy / (sxx * syy).sqrt()) as f32
            } else {
                0.0
            };
            let lufs =
                |r: Result<f64, ebur128::Error>| r.ok().filter(|v| v.is_finite()).unwrap_or(-200.0);
            let m = Meters {
                position: from_rate(
                    s.played.load(Ordering::Relaxed),
                    s.rate.load(Ordering::Relaxed),
                ),
                playing,
                peak,
                true_peak: tpeak,
                // The windowed readings fall to silence when playback stops; the totals stay.
                momentary: if playing {
                    lufs(ebu.loudness_momentary())
                } else {
                    -200.0
                },
                short_term: if playing {
                    lufs(ebu.loudness_shortterm())
                } else {
                    -200.0
                },
                integrated: lufs(ebu.loudness_global()),
                range: ebu.loudness_range().unwrap_or(0.0),
                max_true_peak: max_tp,
                correlation: corr,
                scope: std::mem::take(&mut scope),
            };
            let _ = app.emit("meters", m);
            peak = [0.0; 2];
            tpeak = [0.0; 2];
            (sxy, sxx, syy) = (0.0, 0.0, 0.0);
        }
        thread::sleep(Duration::from_millis(5));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adapter_resamples_to_the_device_rate_in_step() {
        let mut a = RateAdapter::new(96_000, 48_000).unwrap();
        let input: Vec<f32> = (0..96_000)
            .flat_map(|i| {
                let v = (i as f32 * 1000.0 / 96_000.0 * std::f32::consts::TAU).sin() * 0.5;
                [v, v]
            })
            .collect();
        let (mut out, mut all) = (Vec::new(), Vec::new());
        for block in input.chunks(2 * 700) {
            a.process(block, &mut out);
            all.extend_from_slice(&out);
        }
        let frames = all.len() / 2;
        // Whole input blocks only; the filter delay is dropped, not played.
        assert!((46_000..=48_000).contains(&frames), "{frames}");
        let peak = all[20_000..].iter().fold(0f32, |m, s| m.max(s.abs()));
        assert!((0.49..0.51).contains(&peak), "{peak}");
        // With the filter delay skipped, a sine starting at zero starts within a sample of zero.
        assert!(all[0].abs() < 0.1, "{}", all[0]);
        a.reset();
        a.process(&input[..2 * 2048], &mut out);
        assert!((out.len() / 2).abs_diff(1024 - a.resampler.output_delay()) <= 2);
    }
}
