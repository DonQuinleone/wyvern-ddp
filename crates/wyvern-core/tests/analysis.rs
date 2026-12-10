use std::fs;
use std::path::Path;

use wyvern_core::audio::analysis::{detect_pauses, find_peaks};
use wyvern_core::import::{ImportOptions, import_audio};
use wyvern_core::pauses::{self, PauseOptions};
use wyvern_core::project::{Project, ProjectSettings};

/// Writes a 44.1 kHz stereo WAV of a 1 kHz sine whose level changes once per segment.
fn write_levels(path: &Path, segments: &[(f64, u32)]) {
    let mut data = Vec::new();
    for &(amp, seconds) in segments {
        for i in 0..44_100 * seconds as usize {
            let v = ((i as f64 * 1000.0 / 44_100.0 * std::f64::consts::TAU).sin() * amp * 32_767.0)
                as i16;
            data.extend_from_slice(&v.to_le_bytes());
            data.extend_from_slice(&v.to_le_bytes());
        }
    }
    let mut w = Vec::new();
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes());
    w.extend_from_slice(&2u16.to_le_bytes());
    w.extend_from_slice(&44_100u32.to_le_bytes());
    w.extend_from_slice(&(44_100u32 * 4).to_le_bytes());
    w.extend_from_slice(&4u16.to_le_bytes());
    w.extend_from_slice(&16u16.to_le_bytes());
    w.extend_from_slice(b"data");
    w.extend_from_slice(&(data.len() as u32).to_le_bytes());
    w.extend_from_slice(&data);
    fs::write(path, w).unwrap();
}

#[test]
fn a_held_level_is_one_peak() {
    let dir = tempfile::tempdir().unwrap();
    let wav = dir.path().join("levels.wav");
    write_levels(&wav, &[(0.5, 4), (0.9, 3), (0.5, 2)]);
    let mut p = Project::default();
    import_audio(
        &mut p,
        &[wav],
        &ImportOptions::default(),
        &dir.path().join("cache"),
        &mut |_, _| true,
    )
    .unwrap();
    let clip = &p.clips[0];
    let report = find_peaks(&p, clip.position, clip.end(), 10).unwrap();

    // Each held level is one hit covering all its seconds, loudest first. The second after
    // the loud passage is its own hit because the true-peak filter's tail rings into it.
    let loud = &report.hits[0];
    assert!(
        (loud.true_db - 20.0 * 0.9f64.log10()).abs() < 0.2,
        "{loud:?}"
    );
    assert_eq!(loud.to - loud.from, 3 * 44_100, "{loud:?}");
    assert!(loud.position >= loud.from && loud.position < loud.to);
    let opening = report
        .hits
        .iter()
        .find(|h| h.from <= clip.position)
        .unwrap();
    assert!(
        opening.to - opening.from >= 4 * 44_100 - 44_100,
        "{opening:?}"
    );
    assert!(report.hits.len() <= 4, "{:?}", report.hits);
}

#[test]
fn projects_saved_before_project_settings_still_open() {
    let mut json = serde_json::to_value(Project::default()).unwrap();
    json.as_object_mut().unwrap().remove("settings");
    let p: Project = serde_json::from_value(json).unwrap();
    assert_eq!(p.settings, ProjectSettings::default());
    assert_eq!(p.settings.checksum_file, "CHECKSUM.MD5");
}

#[test]
fn a_silent_stretch_becomes_a_track() {
    let dir = tempfile::tempdir().unwrap();
    let wav = dir.path().join("set.wav");
    write_levels(&wav, &[(0.5, 40), (0.0, 3), (0.5, 40), (0.0, 1), (0.5, 3)]);
    let mut p = Project::default();
    import_audio(
        &mut p,
        &[wav],
        &ImportOptions::default(),
        &dir.path().join("cache"),
        &mut |_, _| true,
    )
    .unwrap();
    let at = p.clips[0].position;
    let s = 44_100;
    let found = detect_pauses(&p, -60.0, s / 2).unwrap();
    // The silence before the clip, the 3 s gap and the 1 s gap.
    assert_eq!(found.len(), 3, "{found:?}");
    assert_eq!(found[0].start, 0);
    assert_eq!(found[1].start, at + 40 * s);
    assert!((at + 43 * s..at + 43 * s + 2).contains(&found[1].end));

    // The 1 s gap would leave a 3 s last track, so only the 3 s gap starts a track.
    let opts = PauseOptions::default();
    assert_eq!(pauses::select(&p, &found, &opts), [1]);
    pauses::apply(&mut p, &found, &opts).unwrap();
    assert_eq!(p.tracks.len(), 2);
    assert_eq!(p.tracks[1].pregap, Some(((at + 40 * s) / 588) as u32));
    assert_eq!(p.tracks[1].start, ((at + 43 * s) / 588) as u32);
}
