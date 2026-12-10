//! CD time: frames (sectors) of 1/75 s, each holding 588 stereo samples at 44.1 kHz.

use std::fmt;

pub const SAMPLE_RATE: u32 = 44_100;
pub const FRAMES_PER_SECOND: u32 = 75;
pub const SAMPLES_PER_FRAME: u64 = 588;
pub const BYTES_PER_SECTOR: u64 = 2352;
/// Mandatory silence before track 1 index 01.
pub const FIRST_PREGAP: u32 = 150;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Msf {
    pub minutes: u32,
    pub seconds: u32,
    pub frames: u32,
}

impl Msf {
    pub fn from_frames(total: u32) -> Self {
        Self {
            minutes: total / (60 * FRAMES_PER_SECOND),
            seconds: (total / FRAMES_PER_SECOND) % 60,
            frames: total % FRAMES_PER_SECOND,
        }
    }

    pub fn to_frames(self) -> u32 {
        (self.minutes * 60 + self.seconds) * FRAMES_PER_SECOND + self.frames
    }

    /// Parses `mm:ss:ff`.
    pub fn parse(s: &str) -> Option<Self> {
        let mut it = s.trim().split(':').map(|p| p.parse::<u32>().ok());
        let (m, sec, f) = (it.next()??, it.next()??, it.next()??);
        if it.next().is_some() || sec >= 60 || f >= FRAMES_PER_SECOND {
            return None;
        }
        Some(Self {
            minutes: m,
            seconds: sec,
            frames: f,
        })
    }
}

impl fmt::Display for Msf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:02}:{:02}:{:02}",
            self.minutes, self.seconds, self.frames
        )
    }
}

pub fn frames_to_samples(frames: u32) -> u64 {
    frames as u64 * SAMPLES_PER_FRAME
}

/// Frame containing `samples`, rounding down.
pub fn samples_to_frames(samples: u64) -> u32 {
    (samples / SAMPLES_PER_FRAME) as u32
}

/// Timeline positions are in 1/44 100 s whatever rate a project runs at. Every supported
/// rate is a multiple of 75, so frame boundaries convert exactly; other positions round to the
/// nearest sample at `rate`.
pub fn to_rate(timeline: u64, rate: u32) -> u64 {
    rescale(timeline, SAMPLE_RATE, rate)
}

/// Samples at `rate` to the nearest timeline position.
pub fn from_rate(samples: u64, rate: u32) -> u64 {
    rescale(samples, rate, SAMPLE_RATE)
}

fn rescale(n: u64, from: u32, to: u32) -> u64 {
    if from == to {
        return n;
    }
    ((n as u128 * to as u128 + from as u128 / 2) / from as u128) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        for f in [0, 1, 74, 75, 4499, 4500, 359_999] {
            assert_eq!(Msf::from_frames(f).to_frames(), f);
        }
        assert_eq!(Msf::from_frames(6468).to_string(), "01:26:18");
        assert_eq!(Msf::parse("01:26:18").unwrap().to_frames(), 6468);
        assert!(Msf::parse("00:60:00").is_none());
        assert!(Msf::parse("00:00:75").is_none());
    }

    #[test]
    fn converts_rates() {
        assert_eq!(to_rate(588, 48_000), 640);
        assert_eq!(to_rate(588 * 4500, 96_000), 1280 * 4500);
        assert_eq!(from_rate(640, 48_000), 588);
        assert_eq!(to_rate(12_345, SAMPLE_RATE), 12_345);
        assert_eq!(from_rate(to_rate(1, 48_000), 48_000), 1);
    }
}
