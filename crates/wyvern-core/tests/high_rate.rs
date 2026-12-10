use std::fs;
use std::path::Path;

use wyvern_core::audio::pcm::{self, PcmReader};
use wyvern_core::ddp;
use wyvern_core::export::audio::{AudioExportOptions, export_track, export_whole_disc};
use wyvern_core::export::write_ddp;
use wyvern_core::import::{ImportOptions, ensure_converted, import_audio};
use wyvern_core::msf::SAMPLES_PER_FRAME;
use wyvern_core::project::{ChannelMap, Project};

/// 24-bit stereo sine at half scale; returns the interleaved sample values.
fn write_wav(path: &Path, rate: u32, frames: usize) -> Vec<i32> {
    let mut data = Vec::new();
    let mut samples = Vec::new();
    for i in 0..frames {
        for c in 0..2 {
            let x = (i as f64 * (1000.0 + 500.0 * c as f64) / rate as f64 * std::f64::consts::TAU)
                .sin();
            let v = (x * 4_194_304.0) as i32;
            samples.push(v);
            data.extend_from_slice(&v.to_le_bytes()[..3]);
        }
    }
    let mut w = b"RIFF".to_vec();
    w.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    for v in [16u32, 0x0002_0001, rate, rate * 6, 0x0018_0006] {
        w.extend_from_slice(&v.to_le_bytes());
    }
    w.extend_from_slice(b"data");
    w.extend_from_slice(&(data.len() as u32).to_le_bytes());
    w.extend_from_slice(&data);
    fs::write(path, w).unwrap();
    samples
}

fn read(path: &Path) -> (pcm::PcmLayout, Vec<f32>) {
    let layout = pcm::probe(path).unwrap().unwrap();
    let mut r = PcmReader::open(path, layout.clone(), ChannelMap::Both).unwrap();
    let mut buf = vec![0f32; layout.frames as usize * 2];
    r.read(0, &mut buf).unwrap();
    (layout, buf)
}

fn project_at(rate: u32, files: &[&Path], cache: &Path) -> Project {
    let mut p = Project::default();
    p.settings.sample_rate = rate;
    import_audio(
        &mut p,
        &files.iter().map(|f| f.to_path_buf()).collect::<Vec<_>>(),
        &ImportOptions::default(),
        cache,
        &mut |_, _| true,
    )
    .unwrap();
    p
}

#[test]
fn a_96k_project_plays_its_files_untouched_and_writes_a_44k_ddp() {
    let tmp = tempfile::tempdir().unwrap();
    let wav = tmp.path().join("hi.wav");
    let samples = write_wav(&wav, 96_000, 96_000 * 5);
    let cache = tmp.path().join("cache");
    let p = project_at(96_000, &[&wav], &cache);
    assert!(p.sources[0].converted.is_none());
    assert_eq!(p.sources[0].length, 44_100 * 5);

    // Exported at the project rate, the file comes back sample for sample.
    let out = tmp.path().join("track.wav");
    let opts = AudioExportOptions {
        sample_rate: 96_000,
        bit_depth: 24,
        include_next_pregap: false,
        ..Default::default()
    };
    export_track(&p, 0, &out, &opts, &mut |_| true).unwrap();
    let (layout, data) = read(&out);
    assert_eq!(layout.sample_rate, 96_000);
    let lead = (p.clips[0].position - p.tracks[0].start as u64 * SAMPLES_PER_FRAME) as usize;
    let lead = lead * 96_000 / 44_100;
    assert!(data[..2 * lead].iter().all(|s| *s == 0.0));
    let got: Vec<i32> = data[2 * lead..2 * lead + samples.len()]
        .iter()
        .map(|s| (s * 8_388_608.0) as i32)
        .collect();
    assert_eq!(got, samples);

    // The DDP is 44.1 kHz with the same length in frames and the same level.
    let dir = tmp.path().join("ddp");
    write_ddp(&p, &dir, &ddp::WriteOptions::default(), &mut |_| true).unwrap();
    let image = fs::read(dir.join(ddp::IMAGE_FILE)).unwrap();
    assert_eq!(image.len() as u64 % 2352, 0);
    let from = p.clips[0].position as usize + 44_100;
    let peak = image[from * 4..(from + 44_100 * 3) * 4]
        .chunks(2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]).unsigned_abs())
        .max()
        .unwrap();
    assert!((16_300..16_500).contains(&peak), "{peak}");

    // A 44.1 kHz rendering of the disc has the same number of samples as the timeline.
    let disc = tmp.path().join("disc.wav");
    export_whole_disc(&p, &disc, &AudioExportOptions::default(), &mut |_| true).unwrap();
    let (layout, _) = read(&disc);
    assert_eq!(
        layout.frames,
        (p.end - p.tracks[0].start) as u64 * SAMPLES_PER_FRAME
    );
}

#[test]
fn changing_the_project_rate_converts_and_converts_back() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("cd.wav");
    let b = tmp.path().join("hi.wav");
    write_wav(&a, 44_100, 44_100 * 4);
    write_wav(&b, 96_000, 96_000 * 4);
    let cache = tmp.path().join("cache");
    let mut p = project_at(44_100, &[&a, &b], &cache);
    assert!(p.sources[0].converted.is_none());
    assert!(p.sources[1].converted.is_some());
    let lengths: Vec<u64> = p.sources.iter().map(|s| s.length).collect();

    p.settings.sample_rate = 96_000;
    ensure_converted(&mut p, &cache, &mut |_| true).unwrap();
    assert!(p.sources[0].converted.is_some());
    assert!(p.sources[1].converted.is_none());
    let converted = p.sources[0].converted.clone().unwrap();
    let (layout, _) = read(&converted);
    assert_eq!(layout.sample_rate, 96_000);
    assert_eq!(
        p.sources.iter().map(|s| s.length).collect::<Vec<_>>(),
        lengths
    );

    p.settings.sample_rate = 44_100;
    ensure_converted(&mut p, &cache, &mut |_| true).unwrap();
    assert!(p.sources[0].converted.is_none());
    assert!(p.sources[1].converted.is_some());
}

#[test]
fn a_source_at_the_wrong_rate_is_refused_rather_than_played_at_the_wrong_speed() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("cd.wav");
    write_wav(&a, 44_100, 44_100);
    let mut p = project_at(44_100, &[&a], &tmp.path().join("cache"));
    p.settings.sample_rate = 48_000;
    let dir = tmp.path().join("ddp");
    assert!(write_ddp(&p, &dir, &ddp::WriteOptions::default(), &mut |_| true).is_err());
}

#[test]
fn the_second_cd_of_a_96k_project_starts_with_its_own_audio() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("a.wav");
    let b = tmp.path().join("b.wav");
    write_wav(&a, 96_000, 96_000 * 4);
    let second = write_wav(&b, 96_000, 96_000 * 4);
    let mut p = project_at(96_000, &[&a, &b], &tmp.path().join("cache"));
    p.start_disc_at(1);
    let disc = p.disc_project(1);

    let out = tmp.path().join("cd2.wav");
    let opts = AudioExportOptions {
        sample_rate: 96_000,
        bit_depth: 24,
        include_next_pregap: false,
        ..Default::default()
    };
    export_track(&disc, 0, &out, &opts, &mut |_| true).unwrap();
    let (_, data) = read(&out);
    let got: Vec<i32> = data
        .iter()
        .map(|s| (s * 8_388_608.0) as i32)
        .skip_while(|v| *v == 0)
        .take(20_000)
        .collect();
    let want: Vec<i32> = second
        .iter()
        .copied()
        .skip_while(|v| *v == 0)
        .take(20_000)
        .collect();
    assert_eq!(got, want);
}
