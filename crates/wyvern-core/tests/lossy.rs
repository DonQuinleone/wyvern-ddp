//! MP3 and Ogg Vorbis export, and adding MP3, Ogg Vorbis and AIFF files (with markers).

use std::fs;
use std::path::{Path, PathBuf};

use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::{MetadataOptions, RawValue};
use wyvern_core::audio::pcm::f64_to_extended;
use wyvern_core::export::audio::{AudioExportOptions, AudioFormat, export_track};
use wyvern_core::import::{ImportOptions, import_audio};
use wyvern_core::markers::file_markers;
use wyvern_core::msf::SAMPLES_PER_FRAME;
use wyvern_core::project::Project;

const RATE: u32 = 44_100;

/// Half-scale 1 kHz sine, 16-bit stereo.
fn sine(rate: u32, frames: usize) -> Vec<i16> {
    (0..frames)
        .flat_map(|i| {
            let v =
                ((i as f64 * 1000.0 / rate as f64 * std::f64::consts::TAU).sin() * 16_384.0) as i16;
            [v, v]
        })
        .collect()
}

fn write_wav(path: &Path, rate: u32, frames: usize, cues: &[(u32, &str)]) {
    let data: Vec<u8> = sine(rate, frames)
        .iter()
        .flat_map(|s| s.to_le_bytes())
        .collect();
    let mut body = b"WAVEfmt ".to_vec();
    for v in [16u32, 0x0002_0001, rate, rate * 4, 0x0010_0004] {
        body.extend_from_slice(&v.to_le_bytes());
    }
    let mut chunk = |id: &[u8; 4], b: &[u8]| {
        body.extend_from_slice(id);
        body.extend_from_slice(&(b.len() as u32).to_le_bytes());
        body.extend_from_slice(b);
        if b.len() % 2 == 1 {
            body.push(0);
        }
    };
    chunk(b"data", &data);
    if !cues.is_empty() {
        let mut cue = (cues.len() as u32).to_le_bytes().to_vec();
        let mut adtl = b"adtl".to_vec();
        for (id, (pos, label)) in cues.iter().enumerate() {
            let id = id as u32 + 1;
            cue.extend_from_slice(&id.to_le_bytes());
            cue.extend_from_slice(&pos.to_le_bytes());
            cue.extend_from_slice(b"data");
            cue.extend_from_slice(&[0; 8]);
            cue.extend_from_slice(&pos.to_le_bytes());
            let mut l = id.to_le_bytes().to_vec();
            l.extend_from_slice(label.as_bytes());
            l.push(0);
            adtl.extend_from_slice(b"labl");
            adtl.extend_from_slice(&(l.len() as u32).to_le_bytes());
            if l.len() % 2 == 1 {
                l.push(0);
            }
            adtl.extend_from_slice(&l);
        }
        chunk(b"cue ", &cue);
        chunk(b"LIST", &adtl);
    }
    let mut w = b"RIFF".to_vec();
    w.extend_from_slice(&(body.len() as u32).to_le_bytes());
    w.extend(body);
    fs::write(path, w).unwrap();
}

fn write_aiff(path: &Path, rate: u32, frames: usize, marks: &[(u32, &str)]) {
    let mut comm = 2u16.to_be_bytes().to_vec();
    comm.extend_from_slice(&(frames as u32).to_be_bytes());
    comm.extend_from_slice(&16u16.to_be_bytes());
    comm.extend_from_slice(&f64_to_extended(rate as f64));
    let mut mark = (marks.len() as u16).to_be_bytes().to_vec();
    for (id, (pos, name)) in marks.iter().enumerate() {
        mark.extend_from_slice(&(id as u16 + 1).to_be_bytes());
        mark.extend_from_slice(&pos.to_be_bytes());
        mark.push(name.len() as u8);
        mark.extend_from_slice(name.as_bytes());
        if name.len() % 2 == 0 {
            mark.push(0);
        }
    }
    let mut ssnd = vec![0u8; 8];
    ssnd.extend(sine(rate, frames).iter().flat_map(|s| s.to_be_bytes()));
    let mut body = b"AIFF".to_vec();
    for (id, b) in [(b"COMM", comm), (b"MARK", mark), (b"SSND", ssnd)] {
        body.extend_from_slice(id);
        body.extend_from_slice(&(b.len() as u32).to_be_bytes());
        body.extend_from_slice(&b);
    }
    let mut w = b"FORM".to_vec();
    w.extend_from_slice(&(body.len() as u32).to_be_bytes());
    w.extend(body);
    fs::write(path, w).unwrap();
}

fn add(p: &mut Project, files: &[PathBuf], markers: bool, cache: &Path) {
    let opts = ImportOptions {
        markers_to_tracks: markers,
        ..Default::default()
    };
    import_audio(p, files, &opts, cache, &mut |_, _| true).unwrap();
}

/// One 6-second track with album metadata and a cover.
fn tagged_project(dir: &Path) -> Project {
    let wav = dir.join("01 Sine.wav");
    write_wav(&wav, RATE, RATE as usize * 6, &[]);
    let mut p = Project::default();
    add(&mut p, &[wav], false, &dir.join("cache"));
    p.album.text.title = "Example Album".into();
    p.album.text.performer = "Example Artist".into();
    p.album.year = "2026".into();
    p.tracks[0].isrc = "GBXYZ2600001".into();
    let cover = dir.join("cover.png");
    let mut enc = png::Encoder::new(fs::File::create(&cover).unwrap(), 8, 8);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .unwrap()
        .write_image_data(&[90; 8 * 8 * 3])
        .unwrap();
    p.album.cover = Some(cover);
    p
}

struct Decoded {
    rate: u32,
    samples: Vec<f32>,
    tags: Vec<(String, String)>,
    pictures: usize,
}

fn decode(path: &Path) -> Decoded {
    let mss = MediaSourceStream::new(Box::new(fs::File::open(path).unwrap()), Default::default());
    let mut hint = Hint::new();
    hint.with_extension(path.extension().unwrap().to_str().unwrap());
    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .unwrap();
    let track = format.default_track(TrackType::Audio).unwrap().clone();
    let params = track.codec_params.as_ref().unwrap().audio().unwrap();
    let rate = params.sample_rate.unwrap();
    let mut dec = symphonia::default::get_codecs()
        .make_audio_decoder(params, &AudioDecoderOptions::default().gapless(true))
        .unwrap();
    let mut samples = Vec::new();
    let mut buf = Vec::<f32>::new();
    while let Ok(Some(packet)) = format.next_packet() {
        let audio = dec.decode(&packet).unwrap();
        audio.copy_to_vec_interleaved(&mut buf);
        samples.extend_from_slice(&buf);
    }
    let (mut tags, mut pictures) = (Vec::new(), 0);
    if let Some(rev) = format.metadata().skip_to_latest() {
        let containers =
            std::iter::once(&rev.media).chain(rev.per_track.iter().map(|t| &t.metadata));
        for c in containers {
            pictures += c.visuals.len();
            for t in &c.tags {
                if let RawValue::String(v) = &t.raw.value {
                    tags.push((t.raw.key.to_uppercase(), v.to_string()));
                }
            }
        }
    }
    Decoded {
        rate,
        samples,
        tags,
        pictures,
    }
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0f32, |m, s| m.max(s.abs()))
}

fn track_frames(p: &Project) -> usize {
    (p.end - p.tracks[0].start) as usize * SAMPLES_PER_FRAME as usize
}

#[test]
fn mp3_export_keeps_length_level_and_tags() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tagged_project(tmp.path());
    let expected = track_frames(&p);
    for (vbr, rate) in [(true, 44_100), (false, 48_000)] {
        let path = tmp.path().join(format!("track-{rate}.mp3"));
        let opts = AudioExportOptions {
            format: AudioFormat::Mp3,
            sample_rate: rate,
            mp3_vbr: vbr,
            mp3_bitrate: 256,
            ..Default::default()
        };
        export_track(&p, 0, &path, &opts, &mut |_| true).unwrap();
        let d = decode(&path);
        assert_eq!(d.rate, rate);
        // The LAME info frame lets the decoder trim the encoder delay and padding exactly.
        let frames = expected * rate as usize / RATE as usize;
        assert_eq!(d.samples.len() / 2, frames, "vbr {vbr}");
        let mid = &d.samples[frames / 2..frames];
        assert!((0.47..0.53).contains(&peak(mid)), "{}", peak(mid));

        use id3::TagLike;
        let tag = id3::Tag::read_from_path(&path).unwrap();
        assert_eq!(tag.title(), Some("Sine"));
        assert_eq!(tag.artist(), Some("Example Artist"));
        assert_eq!(tag.album(), Some("Example Album"));
        assert_eq!(tag.track(), Some(1));
        assert_eq!(
            tag.get("TSRC").and_then(|f| f.content().text()),
            Some("GBXYZ2600001")
        );
        assert_eq!(tag.date_recorded().map(|d| d.year), Some(2026));
        assert_eq!(tag.pictures().count(), 1);
    }
}

#[test]
fn ogg_export_keeps_length_level_and_comments() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tagged_project(tmp.path());
    let expected = track_frames(&p);
    let path = tmp.path().join("track.ogg");
    let opts = AudioExportOptions {
        format: AudioFormat::Ogg,
        sample_rate: 48_000,
        ..Default::default()
    };
    export_track(&p, 0, &path, &opts, &mut |_| true).unwrap();
    let d = decode(&path);
    assert_eq!(d.rate, 48_000);
    let frames = expected * 48_000 / RATE as usize;
    assert_eq!(d.samples.len() / 2, frames);
    let mid = &d.samples[frames / 2..frames];
    assert!((0.47..0.53).contains(&peak(mid)), "{}", peak(mid));
    for (k, v) in [
        ("TITLE", "Sine"),
        ("ARTIST", "Example Artist"),
        ("ALBUM", "Example Album"),
        ("TRACKNUMBER", "1"),
        ("ISRC", "GBXYZ2600001"),
        ("DATE", "2026"),
    ] {
        assert!(
            d.tags.iter().any(|(a, b)| a == k && b == v),
            "{k}={v} missing from {:?}",
            d.tags
        );
    }
    assert_eq!(d.pictures, 1);

    let bad = AudioExportOptions {
        sample_rate: 96_000,
        ..opts
    };
    assert!(export_track(&p, 0, &path, &bad, &mut |_| true).is_err());
}

#[test]
fn mp3_and_ogg_files_can_be_added() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tagged_project(tmp.path());
    let expected = track_frames(&p) as i64;
    let mut files = Vec::new();
    for format in [AudioFormat::Mp3, AudioFormat::Ogg] {
        let path = tmp.path().join(format!("added.{}", format.extension()));
        let opts = AudioExportOptions {
            format,
            ..Default::default()
        };
        export_track(&p, 0, &path, &opts, &mut |_| true).unwrap();
        files.push(path);
    }
    let mut q = Project::default();
    add(&mut q, &files, true, &tmp.path().join("cache"));
    assert_eq!(q.tracks.len(), 2, "neither format holds markers");
    for s in &q.sources {
        assert!(s.converted.is_some());
        // Conversion keeps encoder delay and padding, as it always has: at most a few frames.
        let extra = s.length as i64 - expected;
        assert!((0..4_000).contains(&extra), "{}: {extra}", s.path.display());
        assert!(file_markers(&s.path).unwrap().is_empty());
    }
}

#[test]
fn markers_in_wav_and_aiff_files_start_tracks() {
    let tmp = tempfile::tempdir().unwrap();
    let wav = tmp.path().join("set.wav");
    let aif = tmp.path().join("live.aif");
    let len = RATE as usize * 30;
    write_wav(
        &wav,
        RATE,
        len,
        &[(0, "Opening"), (RATE * 10, "Second"), (RATE * 20, "")],
    );
    write_aiff(&aif, 48_000, 48_000 * 20, &[(48_000 * 12, "Encore")]);
    let cache = tmp.path().join("cache");

    let mut p = Project::default();
    add(&mut p, &[wav.clone(), aif.clone()], true, &cache);
    let titles: Vec<&str> = p.tracks.iter().map(|t| t.text.title.as_str()).collect();
    assert_eq!(titles, ["Opening", "Second", "", "live", "Encore"]);
    let clip = |i: usize| p.clips[i].position;
    let frame = |at: u64| ((at + SAMPLES_PER_FRAME / 2) / SAMPLES_PER_FRAME) as u32;
    assert_eq!(p.tracks[1].start, frame(clip(0) + RATE as u64 * 10));
    assert_eq!(p.tracks[2].start, frame(clip(0) + RATE as u64 * 20));
    assert_eq!(p.tracks[4].start, frame(clip(1) + RATE as u64 * 12));
    let aiff = &p.sources[1];
    assert_eq!(aiff.info.format, "AIFF");
    assert_eq!(aiff.length, RATE as u64 * 20);

    let mut q = Project::default();
    add(&mut q, &[wav, aif], false, &cache);
    assert_eq!(q.tracks.len(), 2);
}
