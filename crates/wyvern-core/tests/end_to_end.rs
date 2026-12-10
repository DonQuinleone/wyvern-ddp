use std::fs;
use std::path::{Path, PathBuf};

use wyvern_core::ddp::{self, Level};
use wyvern_core::export::write_ddp;
use wyvern_core::import::{ImportOptions, import_audio, project_from_ddp};
use wyvern_core::msf::{FIRST_PREGAP, SAMPLES_PER_FRAME};
use wyvern_core::project::Project;
use wyvern_core::validate;

/// Writes a PCM WAV with a deterministic signal; returns the interleaved samples written.
fn write_wav(
    path: &Path,
    rate: u32,
    channels: u16,
    bits: u16,
    frames: usize,
    seed: i32,
) -> Vec<i32> {
    let mut data = Vec::new();
    let mut samples = Vec::new();
    let bytes = (bits / 8) as usize;
    for i in 0..frames {
        for c in 0..channels as i32 {
            let x = ((i as f64 * (220.0 + 110.0 * c as f64 + seed as f64) / rate as f64)
                * std::f64::consts::TAU)
                .sin();
            let v = (x * 0.5 * ((1i64 << (bits - 1)) as f64)) as i32 + seed;
            samples.push(v);
            data.extend_from_slice(&v.to_le_bytes()[..bytes]);
        }
    }
    let block = channels as u32 * bytes as u32;
    let mut w = Vec::new();
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes());
    w.extend_from_slice(&channels.to_le_bytes());
    w.extend_from_slice(&rate.to_le_bytes());
    w.extend_from_slice(&(rate * block).to_le_bytes());
    w.extend_from_slice(&(block as u16).to_le_bytes());
    w.extend_from_slice(&bits.to_le_bytes());
    w.extend_from_slice(b"data");
    w.extend_from_slice(&(data.len() as u32).to_le_bytes());
    w.extend_from_slice(&data);
    fs::write(path, w).unwrap();
    samples
}

fn album(dir: &Path) -> (Project, Vec<PathBuf>, Vec<Vec<i32>>) {
    let paths: Vec<PathBuf> = (1..=3)
        .map(|i| dir.join(format!("0{i}_Track_{i}.wav")))
        .collect();
    let lens = [44_100 * 6 + 17, 44_100 * 5, 44_100 * 7 + 333];
    let samples: Vec<Vec<i32>> = paths
        .iter()
        .zip(lens)
        .enumerate()
        .map(|(i, (p, n))| write_wav(p, 44_100, 2, 16, n, i as i32 * 3 + 1))
        .collect();
    let mut p = Project::default();
    import_audio(
        &mut p,
        &paths,
        &ImportOptions::default(),
        &dir.join("cache"),
        &mut |_, _| true,
    )
    .unwrap();
    (p, paths, samples)
}

#[test]
fn import_places_tracks_like_a_mastering_tool() {
    let tmp = tempfile::tempdir().unwrap();
    let (p, _, _) = album(tmp.path());
    assert_eq!(p.tracks.len(), 3);
    assert_eq!(p.tracks[0].start, FIRST_PREGAP);
    assert_eq!(
        p.clips[0].position,
        (FIRST_PREGAP + 32) as u64 * SAMPLES_PER_FRAME
    );
    assert_eq!(p.tracks[0].text.title, "Track 1");
    // Default 2 s pause, track start 15 frames before the audio, pregap 3 frames after the previous audio.
    let end1 = p.clips[0].end().div_ceil(SAMPLES_PER_FRAME) as u32;
    assert_eq!(p.clips[1].position, (end1 + 150) as u64 * SAMPLES_PER_FRAME);
    assert_eq!(p.tracks[1].start, end1 + 150 - 15);
    assert_eq!(p.tracks[1].pregap, Some(end1 + 3));
    assert_eq!(
        p.end,
        p.clips[2].end().div_ceil(SAMPLES_PER_FRAME) as u32 + 60
    );
    assert!(
        validate::project(&p, 79 * 4500 + 48 * 75)
            .iter()
            .all(|i| i.severity != validate::Severity::Error)
    );
}

#[test]
fn ddp_round_trip_is_bit_exact() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut p, _, samples) = album(tmp.path());
    p.album.text.title = "Example Album".into();
    p.album.text.performer = "Example Artist".into();
    p.album.upc = "4006381333931".into();
    for (i, t) in p.tracks.iter_mut().enumerate() {
        t.isrc = format!("GBXYZ26000{:02}", i + 1);
    }
    let sub = p.tracks[1].start + 150;
    p.tracks[1].indexes.push(sub);
    p.tracks[2].copy_permitted = true;

    let out = tmp.path().join("ddp");
    write_ddp(&p, &out, &ddp::WriteOptions::default(), &mut |_| true).unwrap();
    let (report, img) = ddp::verify(&out, &mut |_| {});
    assert_eq!(report.worst(), Level::Ok, "{:#?}", report.findings);
    let disc = img.unwrap().disc().unwrap();
    assert_eq!(disc, p.disc());

    // Every clip's samples appear unchanged at its position in IMAGE.DAT.
    let image = fs::read(out.join(ddp::IMAGE_FILE)).unwrap();
    assert_eq!(image.len() as u64, p.end as u64 * 2352);
    for (clip, src) in p.clips.iter().zip(&samples) {
        let at = clip.position as usize * 4;
        let got: Vec<i32> = image[at..at + src.len() * 2]
            .chunks(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]) as i32)
            .collect();
        assert_eq!(&got, src);
    }
    // Silence between clips stays digital silence.
    let gap = (p.clips[0].end() as usize * 4)..(p.clips[1].position as usize * 4);
    assert!(image[gap].iter().all(|b| *b == 0));

    // Re-importing the DDP gives the same disc.
    let again = project_from_ddp(&out).unwrap();
    assert_eq!(again.disc(), p.disc());
}

#[test]
fn converts_other_rates_and_mono() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("hi-res.wav");
    let b = tmp.path().join("mono.wav");
    write_wav(&a, 48_000, 2, 24, 48_000 * 5, 0);
    write_wav(&b, 44_100, 1, 16, 44_100 * 5, 0);
    let mut p = Project::default();
    import_audio(
        &mut p,
        &[a, b],
        &ImportOptions::default(),
        &tmp.path().join("cache"),
        &mut |_, _| true,
    )
    .unwrap();
    let s0 = &p.sources[0];
    assert!(s0.converted.is_some());
    assert!((s0.length as i64 - 44_100 * 5).abs() <= 1, "{}", s0.length);
    assert!(p.sources[1].converted.is_none());

    let out = tmp.path().join("ddp");
    write_ddp(&p, &out, &ddp::WriteOptions::default(), &mut |_| true).unwrap();
    let image = fs::read(out.join(ddp::IMAGE_FILE)).unwrap();
    // Mono plays on both channels.
    let at = (p.clips[1].position as usize + 1000) * 4;
    assert_eq!(image[at..at + 2], image[at + 2..at + 4]);
    // The converted sine keeps its level (about -6 dBFS peak).
    let peak = image[p.clips[0].position as usize * 4..p.clips[0].end() as usize * 4]
        .chunks(2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]).unsigned_abs())
        .max()
        .unwrap();
    assert!((16_000..16_700).contains(&peak), "{peak}");
}

#[test]
fn validation_catches_red_book_problems() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut p, _, _) = album(tmp.path());
    p.tracks[0].start = 100;
    p.tracks[1].isrc = "GB-XYZ-26-0001".into();
    p.tracks[2].start = p.tracks[1].start + 100;
    p.tracks[2].pregap = None;
    p.album.upc = "4006381333932".into();
    let codes: Vec<&str> = validate::project(&p, 359_100)
        .iter()
        .map(|i| i.code)
        .collect();
    for c in ["first-pregap", "isrc", "track-too-short", "upc"] {
        assert!(codes.contains(&c), "{c} missing from {codes:?}");
    }
    let out = tmp.path().join("ddp");
    assert!(write_ddp(&p, &out, &ddp::WriteOptions::default(), &mut |_| true).is_err());
}

#[test]
fn project_file_round_trip() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut p, _, _) = album(tmp.path());
    p.album.text.title = "Sävé & Lóad".into();
    let path = tmp.path().join("album.wyvern");
    p.save(&path).unwrap();
    let json = fs::read_to_string(&path).unwrap();
    assert!(
        json.contains("\"01_Track_1.wav\""),
        "paths beside the project are stored relative"
    );
    assert_eq!(Project::load(&path).unwrap(), p);
}
