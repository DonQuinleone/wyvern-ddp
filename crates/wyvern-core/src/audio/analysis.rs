//! Level analysis: sample and true peaks, waveform overviews and pause detection.

use serde::{Deserialize, Serialize};

use super::mix::Mixer;
use crate::Result;
use crate::msf::{from_rate, to_rate};
use crate::project::Project;

pub fn gain_to_db(g: f64) -> f64 {
    if g <= 0.0 {
        f64::NEG_INFINITY
    } else {
        20.0 * g.log10()
    }
}

/// 4x oversampling interpolator for true-peak estimation (ITU-R BS.1770 style, 48 taps).
pub struct TruePeak {
    phases: [[f32; 12]; 4],
    history: [[f32; 12]; 2],
    pos: usize,
}

impl Default for TruePeak {
    fn default() -> Self {
        Self::new()
    }
}

impl TruePeak {
    pub fn new() -> Self {
        let mut phases = [[0f32; 12]; 4];
        for (p, phase) in phases.iter_mut().enumerate() {
            for (k, tap) in phase.iter_mut().enumerate() {
                // Windowed sinc centred between taps 5 and 6, offset by p/4.
                let x = (k as f64 - 5.5) - (p as f64 / 4.0 - 0.5);
                let sinc = if x.abs() < 1e-9 {
                    1.0
                } else {
                    (std::f64::consts::PI * x).sin() / (std::f64::consts::PI * x)
                };
                let w = 0.5 + 0.5 * (std::f64::consts::PI * x / 6.5).cos();
                *tap = (sinc * w.max(0.0)) as f32;
            }
        }
        Self {
            phases,
            history: [[0.0; 12]; 2],
            pos: 0,
        }
    }

    /// Feeds one stereo frame; returns the largest absolute interpolated value.
    pub fn push(&mut self, l: f32, r: f32) -> f32 {
        self.history[0][self.pos] = l;
        self.history[1][self.pos] = r;
        self.pos = (self.pos + 1) % 12;
        let mut peak = 0f32;
        for ch in &self.history {
            for phase in &self.phases {
                let mut acc = 0f32;
                for (k, tap) in phase.iter().enumerate() {
                    acc += tap * ch[(self.pos + k) % 12];
                }
                peak = peak.max(acc.abs());
            }
        }
        peak.max(l.abs()).max(r.abs())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PeakHit {
    /// Timeline sample of the loudest moment.
    pub position: u64,
    /// Start and end of the run of seconds at this level.
    pub from: u64,
    pub to: u64,
    pub sample_db: f64,
    pub true_db: f64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct PeakReport {
    pub sample_peak_db: f64,
    pub true_peak_db: f64,
    /// Loudest moments, loudest first; consecutive seconds at the same level are one hit.
    pub hits: Vec<PeakHit>,
}

/// Scans the mix between two timeline samples.
pub fn find_peaks(project: &Project, start: u64, end: u64, max_hits: usize) -> Result<PeakReport> {
    let mut mixer = Mixer::new(project)?;
    let rate = mixer.rate();
    let (start, end) = (to_rate(start, rate), to_rate(end, rate));
    let mut tp = TruePeak::new();
    let block = rate as u64;
    let mut buf = vec![0f32; block as usize * 2];
    let mut report = PeakReport {
        sample_peak_db: f64::NEG_INFINITY,
        true_peak_db: f64::NEG_INFINITY,
        hits: Vec::new(),
    };
    let mut pos = start;
    while pos < end {
        let n = (end - pos).min(block) as usize;
        mixer.render(pos, &mut buf[..2 * n])?;
        let (mut sp, mut tpk, mut at) = (0f32, 0f32, pos);
        for i in 0..n {
            let (l, r) = (buf[2 * i], buf[2 * i + 1]);
            let s = l.abs().max(r.abs());
            if s > sp {
                sp = s;
                at = pos + i as u64;
            }
            tpk = tpk.max(tp.push(l, r));
        }
        if sp > 0.0 {
            let hit = PeakHit {
                position: at,
                from: pos,
                to: pos + n as u64,
                sample_db: gain_to_db(sp as f64),
                true_db: gain_to_db(tpk as f64),
            };
            // A limited passage sits at its ceiling for many seconds; report it once.
            match report.hits.last_mut() {
                Some(last) if last.to == hit.from && (last.true_db - hit.true_db).abs() < 0.1 => {
                    last.to = hit.to;
                    if hit.true_db > last.true_db {
                        last.true_db = hit.true_db;
                        last.position = hit.position;
                    }
                    last.sample_db = last.sample_db.max(hit.sample_db);
                }
                _ => report.hits.push(hit),
            }
        }
        pos += n as u64;
    }
    report.sample_peak_db = report
        .hits
        .iter()
        .map(|h| h.sample_db)
        .fold(f64::NEG_INFINITY, f64::max);
    report.true_peak_db = report
        .hits
        .iter()
        .map(|h| h.true_db)
        .fold(f64::NEG_INFINITY, f64::max);
    report.hits.sort_by(|a, b| b.true_db.total_cmp(&a.true_db));
    report.hits.truncate(max_hits);
    for h in &mut report.hits {
        h.position = from_rate(h.position, rate);
        h.from = from_rate(h.from, rate);
        h.to = from_rate(h.to, rate);
    }
    Ok(report)
}

/// Sample and true peak of one source region, before clip gain.
pub fn region_peak(project: &Project, source: u64, offset: u64, length: u64) -> Result<(f64, f64)> {
    let Some(s) = project.source(source) else {
        return Ok((f64::NEG_INFINITY, f64::NEG_INFINITY));
    };
    let mut reader = super::open(s)?;
    let rate = reader.layout().sample_rate;
    let (offset, length) = (to_rate(offset, rate), to_rate(length, rate));
    let mut tp = TruePeak::new();
    let mut buf = vec![0f32; 2 * 65_536];
    let (mut sp, mut tpk) = (0f32, 0f32);
    let mut pos = 0;
    while pos < length {
        let n = (length - pos).min(65_536) as usize;
        reader.read(offset + pos, &mut buf[..2 * n])?;
        for f in buf[..2 * n].chunks(2) {
            sp = sp.max(f[0].abs()).max(f[1].abs());
            tpk = tpk.max(tp.push(f[0], f[1]));
        }
        pos += n as u64;
    }
    Ok((gain_to_db(sp as f64), gain_to_db(tpk as f64)))
}

/// First sample in `from..to` (counted from the project's 00:00:00) where the mix is not
/// digital silence. Only clips that overlap the range are opened.
pub fn first_audio(project: &Project, from: u64, to: u64) -> Result<Option<u64>> {
    let origin = crate::msf::frames_to_samples(project.origin);
    let (a, b) = (origin + from, origin + to);
    let clips: Vec<_> = project
        .audible_clips()
        .filter(|c| c.position < b && c.end() > a)
        .cloned()
        .collect();
    if clips.is_empty() {
        return Ok(None);
    }
    let overlapping = Project {
        clips,
        sources: project.sources.clone(),
        lanes: project.lanes.clone(),
        origin: project.origin,
        ..Default::default()
    };
    let mut mixer = Mixer::new(&overlapping)?;
    let mut buf = vec![0f32; 2 * 44_100];
    let mut pos = from;
    while pos < to {
        let n = (to - pos).min(44_100) as usize;
        mixer.render(pos, &mut buf[..2 * n])?;
        if let Some(i) = buf[..2 * n].iter().position(|s| *s != 0.0) {
            return Ok(Some(pos + i as u64 / 2));
        }
        pos += n as u64;
    }
    Ok(None)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pause {
    pub start: u64,
    pub end: u64,
}

/// Finds stretches of the mix below `threshold_db` lasting at least `min_len` samples.
pub fn detect_pauses(project: &Project, threshold_db: f64, min_len: u64) -> Result<Vec<Pause>> {
    let mut mixer = Mixer::new(project)?;
    let rate = mixer.rate();
    let end = to_rate(project.audio_end(), rate);
    let min_len = to_rate(min_len, rate);
    let threshold = 10f64.powf(threshold_db / 20.0) as f32;
    let block = rate as u64;
    let mut buf = vec![0f32; block as usize * 2];
    let mut pauses = Vec::new();
    let mut quiet_since: Option<u64> = None;
    let mut pos = 0;
    while pos < end {
        let n = (end - pos).min(block) as usize;
        mixer.render(pos, &mut buf[..2 * n])?;
        for i in 0..n {
            let loud = buf[2 * i].abs() > threshold || buf[2 * i + 1].abs() > threshold;
            let at = pos + i as u64;
            match (loud, quiet_since) {
                (false, None) => quiet_since = Some(at),
                (true, Some(s)) => {
                    if at - s >= min_len {
                        pauses.push(Pause {
                            start: from_rate(s, rate),
                            end: from_rate(at, rate),
                        });
                    }
                    quiet_since = None;
                }
                _ => {}
            }
        }
        pos += n as u64;
    }
    Ok(pauses)
}

/// Waveform overview of a source: per block of `block` timeline samples, (min, max) per channel
/// scaled to i8.
pub fn overview(project: &Project, source: u64, block: u64) -> Result<Vec<[i8; 4]>> {
    let Some(s) = project.source(source) else {
        return Ok(Vec::new());
    };
    let mut reader = super::open(s)?;
    let rate = reader.layout().sample_rate;
    let blocks = s.length.div_ceil(block);
    let mut out = Vec::with_capacity(blocks as usize);
    let mut buf = Vec::new();
    let q = |v: f32| (v.clamp(-1.0, 1.0) * 127.0).round() as i8;
    let mut k = 0;
    while k < blocks {
        // Block boundaries in the source's own samples; whole blocks at 44.1 kHz.
        let first = to_rate(k * block, rate);
        let last = (k + 256).min(blocks);
        let n = to_rate((last * block).min(s.length), rate) - first;
        buf.resize(2 * n as usize, 0.0);
        reader.read(first, &mut buf)?;
        for j in k..last {
            let a_end = to_rate(((j + 1) * block).min(s.length), rate) - first;
            let a_start = to_rate(j * block, rate) - first;
            let (mut a, mut c) = ([1f32, 1f32], [-1f32, -1f32]);
            for f in buf[2 * a_start as usize..2 * a_end as usize].chunks(2) {
                for ch in 0..2 {
                    a[ch] = a[ch].min(f[ch]);
                    c[ch] = c[ch].max(f[ch]);
                }
            }
            out.push([q(a[0]), q(c[0]), q(a[1]), q(c[1])]);
        }
        k = last;
    }
    Ok(out)
}
