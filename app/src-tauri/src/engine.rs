//! Playback: a render thread mixes the project ahead of time into a ring buffer, the audio
//! callback plays it, and a meter thread measures what was actually played.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use wyvern_core::audio::mix::Mixer;
use wyvern_core::project::Project;

const RATE: u32 = 44_100;
const BLOCK: usize = 1024;
const RING: usize = RATE as usize / 5 * 2;

#[derive(Default)]
struct Transport {
    playing: bool,
    /// Next timeline sample the render thread will produce.
    render_pos: u64,
    stop_at: Option<u64>,
    loop_range: Option<(u64, u64)>,
}

struct Shared {
    mixer: Mutex<Option<Mixer>>,
    transport: Mutex<Transport>,
    /// Timeline sample at the speaker.
    played: AtomicU64,
    playing: AtomicBool,
    /// Bumped on every seek; the callback drops queued audio from older generations.
    generation: AtomicU64,
    gen_start: AtomicU64,
    volume: AtomicU32,
    loop_start: AtomicU64,
    loop_len: AtomicU64,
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

pub struct Player {
    shared: Arc<Shared>,
    device_tx: mpsc::Sender<Option<String>>,
    reset_loudness: Arc<AtomicBool>,
}

impl Player {
    pub fn start(app: AppHandle) -> Self {
        let shared = Arc::new(Shared {
            mixer: Mutex::new(None),
            transport: Mutex::new(Transport::default()),
            played: AtomicU64::new(0),
            playing: AtomicBool::new(false),
            generation: AtomicU64::new(0),
            gen_start: AtomicU64::new(0),
            volume: AtomicU32::new(1f32.to_bits()),
            loop_start: AtomicU64::new(0),
            loop_len: AtomicU64::new(0),
            error: Mutex::new(None),
        });
        let (audio_tx, audio_rx) = rtrb::RingBuffer::<f32>::new(RING);
        let (meter_tx, meter_rx) = rtrb::RingBuffer::<f32>::new(RATE as usize * 2);
        let reset_loudness = Arc::new(AtomicBool::new(true));

        let s = shared.clone();
        thread::Builder::new()
            .name("render".into())
            .spawn(move || render_thread(s, audio_tx))
            .unwrap();

        let (device_tx, device_rx) = mpsc::channel::<Option<String>>();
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
            reset_loudness,
        }
    }

    pub fn set_project(&self, project: &Project) -> Result<(), String> {
        let mixer = Mixer::new(project).map_err(|e| e.to_string())?;
        *self.shared.mixer.lock().unwrap() = Some(mixer);
        // Re-render from the speaker position so edits are heard at once.
        if self.shared.playing.load(Ordering::Relaxed) {
            let pos = self.shared.played.load(Ordering::Relaxed);
            self.seek(pos);
        }
        Ok(())
    }

    pub fn play(&self, from: u64, stop_at: Option<u64>) {
        {
            let mut t = self.shared.transport.lock().unwrap();
            t.playing = true;
            t.stop_at = stop_at;
        }
        self.reset_loudness.store(true, Ordering::Relaxed);
        self.seek(from);
        self.shared.playing.store(true, Ordering::Relaxed);
    }

    pub fn stop(&self) {
        self.shared.transport.lock().unwrap().playing = false;
        self.shared.playing.store(false, Ordering::Relaxed);
        self.shared.generation.fetch_add(1, Ordering::AcqRel);
    }

    pub fn seek(&self, pos: u64) {
        let mut t = self.shared.transport.lock().unwrap();
        t.render_pos = pos;
        self.shared.gen_start.store(pos, Ordering::Relaxed);
        self.shared.played.store(pos, Ordering::Relaxed);
        self.shared.generation.fetch_add(1, Ordering::AcqRel);
    }

    pub fn set_loop(&self, range: Option<(u64, u64)>) {
        let mut t = self.shared.transport.lock().unwrap();
        t.loop_range = range.filter(|(a, b)| b > a);
        let (s, l) = t.loop_range.map_or((0, 0), |(a, b)| (a, b - a));
        self.shared.loop_start.store(s, Ordering::Relaxed);
        self.shared.loop_len.store(l, Ordering::Relaxed);
    }

    pub fn set_volume(&self, gain: f32) {
        self.shared.volume.store(gain.to_bits(), Ordering::Relaxed);
    }

    pub fn set_device(&self, name: Option<String>) {
        let _ = self.device_tx.send(name);
    }

    pub fn position(&self) -> (u64, bool) {
        (
            self.shared.played.load(Ordering::Relaxed),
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

fn render_thread(s: Arc<Shared>, mut tx: rtrb::Producer<f32>) {
    let mut buf = vec![0f32; BLOCK * 2];
    loop {
        if !s.playing.load(Ordering::Relaxed) || tx.slots() < BLOCK * 2 {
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

fn pick_config(device: &cpal::Device) -> Option<cpal::StreamConfig> {
    let configs = device.supported_output_configs().ok()?;
    let mut best = None;
    for c in configs {
        if c.channels() < 2 || c.sample_format() != cpal::SampleFormat::F32 {
            continue;
        }
        if let Some(cfg) = c.try_with_sample_rate(RATE).map(|c| c.config()) {
            if cfg.channels == 2 {
                return Some(cfg);
            }
            best.get_or_insert(cfg);
        }
    }
    best
}

fn device_thread(
    s: Arc<Shared>,
    rx: rtrb::Consumer<f32>,
    meter_tx: rtrb::Producer<f32>,
    device_rx: mpsc::Receiver<Option<String>>,
) {
    let host = cpal::default_host();
    let state = Arc::new(Mutex::new((rx, meter_tx)));
    let mut wanted: Option<String> = None;
    loop {
        let device = match &wanted {
            Some(name) => host
                .output_devices()
                .ok()
                .and_then(|mut d| d.find(|d| device_name(d).as_ref() == Some(name)))
                .or_else(|| host.default_output_device()),
            None => host.default_output_device(),
        };
        let stream = device.and_then(|device| {
            let Some(config) = pick_config(&device) else {
                *s.error.lock().unwrap() =
                    Some("the audio device does not support 44.1 kHz stereo playback".into());
                return None;
            };
            let channels = config.channels as usize;
            let s2 = s.clone();
            let st = state.clone();
            let mut seen_generation = u64::MAX;
            let mut scratch = Vec::new();
            let stream = device
                .build_output_stream(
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
                            let played = got as u64 / 2;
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
                .ok()?;
            stream.play().ok()?;
            *s.error.lock().unwrap() = None;
            Some(stream)
        });
        if stream.is_none() && s.error.lock().unwrap().is_none() {
            *s.error.lock().unwrap() = Some("no audio output device".into());
        }
        match device_rx.recv() {
            Ok(name) => {
                drop(stream);
                wanted = name;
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
    let mut ebu = EbuR128::new(2, RATE, mode).unwrap();
    let mut buf = Vec::new();
    let mut max_tp = 0f32;
    let mut last = Instant::now();
    let mut peak = [0f32; 2];
    let mut tpeak = [0f32; 2];
    let (mut sxy, mut sxx, mut syy) = (0f64, 0f64, 0f64);
    let mut scope = Vec::new();
    loop {
        if reset.swap(false, Ordering::Relaxed) {
            ebu = EbuR128::new(2, RATE, mode).unwrap();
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
                position: s.played.load(Ordering::Relaxed),
                playing,
                peak,
                true_peak: tpeak,
                momentary: lufs(ebu.loudness_momentary()),
                short_term: lufs(ebu.loudness_shortterm()),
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
