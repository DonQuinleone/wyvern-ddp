use std::fs;
use std::path::Path;

use wyvern_core::audio::mix::Mixer;
use wyvern_core::fade::FadeShape;
use wyvern_core::import::{ImportOptions, import_audio};
use wyvern_core::project::{Fade, FadeCurve, Project};

/// Writes a 44.1 kHz stereo WAV holding a constant level, so the mix shows the gain envelope.
fn write_dc(path: &Path, level: i16, frames: usize) {
    let mut data = Vec::new();
    for _ in 0..frames * 2 {
        data.extend_from_slice(&level.to_le_bytes());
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
fn the_mixer_applies_custom_curves() {
    let dir = tempfile::tempdir().unwrap();
    let wav = dir.path().join("dc.wav");
    write_dc(&wav, 16_384, 44_100);
    let mut p = Project::default();
    import_audio(
        &mut p,
        &[wav],
        &ImportOptions::default(),
        &dir.path().join("cache"),
        &mut |_, _| true,
    )
    .unwrap();
    let fade_in = Fade {
        length: 4_410,
        curve: FadeCurve::Custom,
        points: vec![[0.2, 0.7], [0.5, 0.75], [0.8, 0.9]],
    };
    let fade_out = Fade {
        length: 4_410,
        curve: FadeCurve::Custom,
        points: vec![[0.5, 0.1]],
    };
    let clip = &mut p.clips[0];
    clip.fade_in = fade_in.clone();
    clip.fade_out = fade_out.clone();
    let (start, len) = (clip.position, clip.length);

    let mut mixer = Mixer::new(&p).unwrap();
    let mut out = vec![0f32; len as usize * 2];
    mixer.render(start, &mut out).unwrap();

    let level = 0.5f64;
    let (si, so) = (FadeShape::new(&fade_in), FadeShape::new(&fade_out));
    for i in [0usize, 441, 882, 2_205, 3_528, 4_409] {
        let want = level * si.gain(i as f64 / 4_410.0);
        assert!(
            (out[2 * i] as f64 - want).abs() < 1e-4,
            "fade-in sample {i}"
        );
    }
    assert!((out[2 * 10_000] as f64 - level).abs() < 1e-6);
    for from_end in [1usize, 1_000, 2_205, 4_000] {
        let i = len as usize - from_end;
        let want = level * so.gain(from_end as f64 / 4_411.0);
        assert!(
            (out[2 * i + 1] as f64 - want).abs() < 1e-4,
            "fade-out sample {from_end} from the end"
        );
    }
    // The drawn shape is heard: the fade-in reaches 70% of full level a fifth of the way in.
    assert!((out[2 * 882] as f64 - 0.35).abs() < 1e-3);
}

#[test]
fn fades_keep_their_saved_form() {
    let old = r#"{"length":4410,"curve":"s-curve"}"#;
    let f: Fade = serde_json::from_str(old).unwrap();
    assert_eq!(f.curve, FadeCurve::SCurve);
    assert!(f.points.is_empty());
    assert_eq!(serde_json::to_string(&f).unwrap(), old);

    let custom = Fade {
        length: 100,
        curve: FadeCurve::Custom,
        points: vec![[0.25, 0.5]],
    };
    let json = serde_json::to_string(&custom).unwrap();
    assert_eq!(
        json,
        r#"{"length":100,"curve":"custom","points":[[0.25,0.5]]}"#
    );
    assert_eq!(serde_json::from_str::<Fade>(&json).unwrap(), custom);

    for (name, curve) in [
        ("cosine", FadeCurve::Cosine),
        ("exponential-steep", FadeCurve::ExponentialSteep),
        ("logarithmic-steep", FadeCurve::LogarithmicSteep),
    ] {
        assert_eq!(
            serde_json::to_string(&curve).unwrap(),
            format!("\"{name}\"")
        );
    }
}
