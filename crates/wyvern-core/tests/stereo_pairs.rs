use std::fs;
use std::path::{Path, PathBuf};

use wyvern_core::audio;
use wyvern_core::export::backup::backup_project;
use wyvern_core::import::{ImportOptions, import_audio, stereo_pairs};
use wyvern_core::project::Project;
use wyvern_core::validate;

/// A 16-bit mono WAV holding one constant value.
fn mono(path: &Path, rate: u32, frames: usize, value: i16) {
    let data: Vec<u8> = (0..frames).flat_map(|_| value.to_le_bytes()).collect();
    let mut w = Vec::new();
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    for v in [16u32, 0x0001_0001, rate, rate * 2, 0x0010_0002] {
        w.extend_from_slice(&v.to_le_bytes());
    }
    w.extend_from_slice(b"data");
    w.extend_from_slice(&(data.len() as u32).to_le_bytes());
    w.extend_from_slice(&data);
    fs::write(path, w).unwrap();
}

fn pair(dir: &Path, left: &str, right: &str, frames: usize) -> [PathBuf; 2] {
    let (l, r) = (dir.join(left), dir.join(right));
    mono(&l, 44_100, frames, 8_192);
    mono(&r, 44_100, frames, -16_384);
    [l, r]
}

#[test]
fn pairs_are_found_by_name_rate_and_length() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let [a, b] = pair(dir, "Song.L.wav", "Song.R.wav", 1000);
    let [c, d] = pair(dir, "take_r.wav", "Take_l.wav", 1000);
    let [e, f] = pair(dir, "Café L.wav", "Café-R.wav", 1000);
    let [g, h] = pair(dir, "Short-L.wav", "Short-R.wav", 1000);
    mono(&h, 44_100, 999, 0);
    let [i, j] = pair(dir, "Rate L.wav", "Rate R.wav", 1000);
    mono(&j, 48_000, 1000, 0);
    let lone = dir.join("Lone_L.wav");
    mono(&lone, 44_100, 1000, 0);
    let paths = vec![a, c, d, e, f, g, h, i, j, lone, b];
    // Separators and case may differ between the two files, and either may come first.
    assert_eq!(stereo_pairs(&paths), [(0, 10), (2, 1), (3, 4)]);
}

#[test]
fn a_pair_plays_as_one_stereo_source() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let [l, r] = pair(dir, "01 Song.L.wav", "01 Song.R.wav", 44_100);
    let other = dir.join("02 Other.wav");
    mono(&other, 44_100, 44_100, 100);
    let opts = ImportOptions {
        join_pairs: true,
        ..Default::default()
    };
    let mut p = Project::default();
    let paths = [l.clone(), other, r.clone()];
    import_audio(&mut p, &paths, &opts, &dir.join("cache"), &mut |_, _| true).unwrap();
    assert_eq!(p.clips.len(), 2);
    assert_eq!(p.clips[0].name, "01 Song (L+R)");
    assert_eq!(p.tracks[0].text.title, "Song");
    let s = &p.sources[0];
    assert_eq!((&s.path, s.right.as_ref()), (&l, Some(&r)));
    assert_eq!(s.info.channels, 2);
    let mut buf = vec![0f32; 200];
    audio::open(s).unwrap().read(500, &mut buf).unwrap();
    assert!(buf.chunks(2).all(|f| f == [0.25, -0.5]), "{:?}", &buf[..4]);

    // Saved beside the files, both paths are relative and come back whole.
    let path = dir.join("pair.wyvern");
    p.save(&path).unwrap();
    let json = fs::read_to_string(&path).unwrap();
    assert!(json.contains("\"right\": \"01 Song.R.wav\""), "{json}");
    let q = Project::load(&path).unwrap();
    assert_eq!(q.sources, p.sources);

    let backup = backup_project(&p, "Pair", &dir.join("backup"), &mut |_| true).unwrap();
    let b = Project::load(&backup).unwrap();
    let right = b.sources[0].right.as_ref().unwrap();
    assert!(right.starts_with(dir.join("backup").join("Audio")));
    assert_eq!(fs::read(right).unwrap(), fs::read(&r).unwrap());

    fs::remove_file(&r).unwrap();
    let issues = validate::project(&p, 79 * 60 * 75);
    assert!(
        issues
            .iter()
            .any(|i| i.code == "missing-file" && i.message.contains("01 Song.R.wav"))
    );
}

#[test]
fn a_pair_at_another_rate_is_converted_to_stereo() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let [l, r] = pair(dir, "Song_L.wav", "Song_R.wav", 44_100);
    let mut p = Project::default();
    p.settings.sample_rate = 48_000;
    let opts = ImportOptions {
        join_pairs: true,
        ..Default::default()
    };
    import_audio(&mut p, &[l, r], &opts, &dir.join("cache"), &mut |_, _| true).unwrap();
    let s = &p.sources[0];
    assert!(s.converted.is_some());
    let mut buf = vec![0f32; 200];
    audio::open(s).unwrap().read(20_000, &mut buf).unwrap();
    for f in buf.chunks(2) {
        assert!(
            (f[0] - 0.25).abs() < 1e-3 && (f[1] + 0.5).abs() < 1e-3,
            "{f:?}"
        );
    }
}
