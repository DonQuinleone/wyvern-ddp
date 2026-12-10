use std::fs;
use std::path::{Path, PathBuf};

use wyvern_core::cdtext::{Charset, LANGUAGE_JAPANESE};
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

/// A folder under `WYVERN_DDP_OUT` when set, for checking with other tools, or else in `tmp`.
fn ddp_dir(tmp: &Path, name: &str) -> PathBuf {
    std::env::var_os("WYVERN_DDP_OUT")
        .map(|d| PathBuf::from(d).join(name))
        .unwrap_or_else(|| tmp.join(name))
}

fn overwrite() -> ddp::WriteOptions {
    ddp::WriteOptions {
        overwrite: true,
        ..Default::default()
    }
}

fn image_samples(image: &[u8], at: u64, n: usize) -> Vec<i32> {
    image[at as usize * 4..at as usize * 4 + n * 2]
        .chunks(2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]) as i32)
        .collect()
}

#[test]
fn two_cd_project_writes_one_image_per_cd() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut p, _, samples) = album(tmp.path());
    p.album.text.title = "Example Set".into();
    p.album.upc = "4006381333931".into();
    let (start, pregap, clip) = (p.tracks[2].start, p.tracks[2].pregap, p.clips[2].position);
    p.start_disc_at(2);
    // The import left 1.76 s before track 3; a CD's first track needs two seconds, so the
    // track and its audio move later while CD 1 keeps its end.
    let by = FIRST_PREGAP - (start - pregap.unwrap());
    assert_eq!(p.tracks[2].start, start + by);
    assert_eq!(p.tracks[2].pregap, pregap);
    assert_eq!(p.clips[2].position, clip + by as u64 * SAMPLES_PER_FRAME);
    let second = p.tracks[2].new_disc.as_mut().unwrap();
    assert_eq!(second.text.title, "Example Set");
    second.text.title = "Example Set, Disc Two".into();
    second.upc = "5012345678900".into();
    assert_eq!(p.disc_count(), 2);
    assert_eq!(p.disc_album(1).upc, "5012345678900");

    let spans = p.disc_spans();
    let boundary = p.tracks[2].pregap.unwrap();
    assert_eq!((spans[0].tracks.clone(), spans[0].end), (0..2, boundary));
    assert_eq!((spans[1].tracks.clone(), spans[1].start), (2..3, boundary));

    let issues = validate::project(&p, 79 * 4500 + 48 * 75);
    assert!(
        issues
            .iter()
            .all(|i| i.severity != validate::Severity::Error),
        "{issues:#?}"
    );
    // A whole multi-CD project is not one image.
    assert!(write_ddp(&p, &tmp.path().join("all"), &overwrite(), &mut |_| true).is_err());

    for (k, span) in spans.iter().enumerate() {
        let d = p.disc_project(k);
        let out = ddp_dir(tmp.path(), &format!("Example CD{}", k + 1));
        write_ddp(&d, &out, &overwrite(), &mut |_| true).unwrap();
        let (report, img) = ddp::verify(&out, &mut |_| {});
        assert_eq!(report.worst(), Level::Ok, "{:#?}", report.findings);
        let disc = img.unwrap().disc().unwrap();
        assert_eq!(disc, d.disc());
        let image = fs::read(out.join(ddp::IMAGE_FILE)).unwrap();
        assert_eq!(image.len() as u64, d.end as u64 * 2352);
        // Each CD starts at 00:00:00 with its own track 1 and keeps its audio bit-exact.
        let origin = span.start as u64 * SAMPLES_PER_FRAME;
        for c in span.tracks.clone() {
            let clip = &p.clips[c];
            let got = image_samples(&image, clip.position - origin, samples[c].len());
            assert_eq!(got, samples[c], "CD {} clip {c}", k + 1);
        }
        let again = project_from_ddp(&out).unwrap();
        assert_eq!(again.album.text.title, d.album.text.title);
        assert_eq!(again.album.upc, d.album.upc);
    }
    let cd2 = p.disc_project(1).disc();
    assert_eq!(cd2.tracks[0].start, p.tracks[2].start - boundary);
    assert!(cd2.tracks[0].start >= FIRST_PREGAP);

    // Track numbers and issue rows follow each CD.
    p.tracks[2].isrc = "bad".into();
    let isrc = validate::project(&p, 359_100)
        .into_iter()
        .find(|i| i.code == "isrc")
        .unwrap();
    assert_eq!((isrc.track, isrc.disc), (Some(2), Some(1)));
    assert!(
        isrc.message.starts_with("CD 2: track 1"),
        "{}",
        isrc.message
    );
}

#[test]
fn hidden_audio_before_track_one() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut p, _, samples) = album(tmp.path());
    p.album.text.title = "Example Album".into();
    // The first file becomes hidden audio in track 1's index 00.
    p.tracks.remove(0);
    p.tracks[0].pregap = Some(0);
    let codes = |p: &Project| {
        validate::project(p, 359_100)
            .into_iter()
            .map(|i| (i.code, i.severity))
            .collect::<Vec<_>>()
    };
    assert!(codes(&p).contains(&("hidden-audio", validate::Severity::Warning)));
    p.tracks[0].hidden_audio = true;
    let now = codes(&p);
    assert!(
        now.contains(&("hidden-audio", validate::Severity::Info)),
        "{now:?}"
    );
    assert!(
        now.iter()
            .all(|c| !c.0.contains("audio") || c.1 == validate::Severity::Info),
        "{now:?}"
    );

    let out = ddp_dir(tmp.path(), "Hidden track");
    write_ddp(&p, &out, &overwrite(), &mut |_| true).unwrap();
    let (report, img) = ddp::verify(&out, &mut |_| {});
    assert_eq!(report.worst(), Level::Ok, "{:#?}", report.findings);
    let img = img.unwrap();
    let pq: Vec<(Option<u8>, u8, u32)> =
        img.pq.iter().map(|e| (e.track, e.index, e.frame)).collect();
    assert_eq!(pq[1], (Some(1), 0, 0), "track 1 index 00 at 00:00:00");
    assert_eq!(pq[2], (Some(1), 1, p.tracks[0].start));
    let image = fs::read(out.join(ddp::IMAGE_FILE)).unwrap();
    let hidden = &p.clips[0];
    assert!(hidden.end() <= p.tracks[0].start as u64 * SAMPLES_PER_FRAME);
    assert_eq!(
        image_samples(&image, hidden.position, samples[0].len()),
        samples[0]
    );

    let again = project_from_ddp(&out).unwrap();
    assert!(again.tracks[0].hidden_audio);
    assert_eq!(again.disc(), p.disc());

    // A first pregap under two seconds is still an error.
    p.tracks[0].start = 100;
    assert!(codes(&p).contains(&("first-pregap", validate::Severity::Error)));
}

#[test]
fn ms_jis_cd_text_in_a_ddp() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut p, _, _) = album(tmp.path());
    p.album.charset = Charset::MsJis;
    p.album.language = LANGUAGE_JAPANESE;
    p.album.text.title = "東京の夜明け".into();
    p.album.text.performer = "山田花子".into();
    for (t, title) in p
        .tracks
        .iter_mut()
        .zip(["さくら", "夏祭り、ふたたび", "雪の朝"])
    {
        t.text.title = title.into();
    }
    assert!(
        validate::project(&p, 359_100)
            .iter()
            .all(|i| i.severity != validate::Severity::Error)
    );
    let out = ddp_dir(tmp.path(), "MS-JIS");
    write_ddp(&p, &out, &overwrite(), &mut |_| true).unwrap();
    let (report, img) = ddp::verify(&out, &mut |_| {});
    assert_eq!(report.worst(), Level::Ok, "{:#?}", report.findings);
    let text = img.unwrap().cdtext.unwrap();
    assert_eq!(text.charset, 0x80);
    assert_eq!(Some(text.text), p.disc().cdtext);
    let again = project_from_ddp(&out).unwrap();
    assert_eq!(again.album.charset, Charset::MsJis);
    assert_eq!(again.tracks[1].text.title, "夏祭り、ふたたび");

    // Text the character set cannot hold is reported on its field.
    p.tracks[1].text.composer = "Ünal".into();
    let issue = validate::project(&p, 359_100)
        .into_iter()
        .find(|i| i.code == "cdtext-charset")
        .unwrap();
    assert_eq!((issue.track, issue.field), (Some(1), Some("composer")));
}

#[test]
fn old_project_files_still_load() {
    let tmp = tempfile::tempdir().unwrap();
    let (p, _, _) = album(tmp.path());
    let mut json = serde_json::to_value(&p).unwrap();
    json["album"].as_object_mut().unwrap().remove("charset");
    for t in json["tracks"].as_array_mut().unwrap() {
        let t = t.as_object_mut().unwrap();
        t.remove("new_disc");
        t.remove("hidden_audio");
    }
    let path = tmp.path().join("old.wyvern");
    fs::write(&path, json.to_string()).unwrap();
    let loaded = Project::load(&path).unwrap();
    assert_eq!(loaded.disc_count(), 1);
    assert_eq!(loaded.disc_project(0), loaded);
    assert_eq!(loaded.tracks, p.tracks);
}

#[test]
fn ddp_dither_can_be_turned_off() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut p, _, samples) = album(tmp.path());
    p.clips[0].gain_db = -3.0;
    let image = |p: &Project, name: &str| {
        let out = tmp.path().join(name);
        write_ddp(p, &out, &ddp::WriteOptions::default(), &mut |_| true).unwrap();
        let bytes = fs::read(out.join(ddp::IMAGE_FILE)).unwrap();
        let at = p.clips[0].position as usize * 4;
        bytes[at..at + samples[0].len() * 2]
            .chunks(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]) as i32)
            .collect::<Vec<i32>>()
    };
    let dithered = image(&p, "dither");
    p.settings.ddp_dither = false;
    let plain = image(&p, "plain");
    let gain = 10f64.powf(-3.0 / 20.0) as f32;
    let rounded: Vec<i32> = samples[0]
        .iter()
        .map(|v| ((*v as f32 / 32_768.0 * gain) * 32_768.0).round() as i32)
        .collect();
    assert_eq!(plain, rounded);
    let changed = dithered.iter().zip(&plain).filter(|(a, b)| a != b).count();
    assert!(changed > samples[0].len() / 4, "{changed}");
    assert!(dithered.iter().zip(&plain).all(|(a, b)| (a - b).abs() <= 1));
}
