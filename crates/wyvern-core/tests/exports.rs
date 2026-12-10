use std::fs;
use std::path::{Path, PathBuf};

use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use wyvern_core::audio::pcm::{self, Encoding, PcmReader};
use wyvern_core::cdtext::Genre;
use wyvern_core::ddp;
use wyvern_core::export::audio::{
    AudioExportOptions, AudioFormat, export_track, export_tracks, export_whole_disc,
    render_filename,
};
use wyvern_core::export::backup::backup_project;
use wyvern_core::export::csv::table_csv;
use wyvern_core::export::pqsheet::{PqSheetOptions, write_pq_sheet};
use wyvern_core::export::write_ddp;
use wyvern_core::export::zip::zip_folder;
use wyvern_core::import::{ImportOptions, import_audio};
use wyvern_core::msf::{FIRST_PREGAP, SAMPLES_PER_FRAME};
use wyvern_core::project::{ChannelMap, Project, Track};
use wyvern_core::{Error, cue};

fn write_wav(path: &Path, rate: u32, frames: usize, seed: i32) -> Vec<i32> {
    let mut data = Vec::new();
    let mut samples = Vec::new();
    for i in 0..frames {
        for c in 0..2 {
            let x = ((i as f64 * (220.0 + 110.0 * c as f64 + seed as f64) / rate as f64)
                * std::f64::consts::TAU)
                .sin();
            let v = (x * 16_384.0) as i32 + seed;
            samples.push(v);
            data.extend_from_slice(&(v as i16).to_le_bytes());
        }
    }
    let mut w = Vec::new();
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    for v in [16u32, 0x0002_0001, rate, rate * 4, 0x0010_0004] {
        w.extend_from_slice(&v.to_le_bytes());
    }
    w.extend_from_slice(b"data");
    w.extend_from_slice(&(data.len() as u32).to_le_bytes());
    w.extend_from_slice(&data);
    fs::write(path, w).unwrap();
    samples
}

fn png(path: &Path) {
    let file = fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(file, 64, 32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header().unwrap();
    let px: Vec<u8> = (0..64 * 32)
        .flat_map(|i| {
            [
                (i % 64 * 4) as u8,
                40,
                160,
                if i % 64 < 8 { 0 } else { 255 },
            ]
        })
        .collect();
    w.write_image_data(&px).unwrap();
}

/// Three tracks with metadata; the second has a pregap and an index 02.
fn album(dir: &Path) -> (Project, Vec<Vec<i32>>) {
    let paths: Vec<PathBuf> = (1..=3)
        .map(|i| dir.join(format!("0{i}_Song_{i}.wav")))
        .collect();
    let lens = [44_100 * 4 + 17, 44_100 * 5, 44_100 * 5 + 333];
    let samples = paths
        .iter()
        .zip(lens)
        .enumerate()
        .map(|(i, (p, n))| write_wav(p, 44_100, n, i as i32 * 3 + 1))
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
    p.album.text.title = "Example Album".into();
    p.album.text.performer = "Example Artist".into();
    p.album.text.composer = "Example Composer".into();
    p.album.upc = "4006381333931".into();
    p.album.genre = Some(Genre {
        code: 14,
        text: String::new(),
    });
    for (i, t) in p.tracks.iter_mut().enumerate() {
        t.isrc = format!("GBXYZ26000{:02}", i + 1);
        t.text.songwriter = "Example Writer".into();
    }
    p.tracks[0].text.title = "First, \"Quoted\"".into();
    p.tracks[1].text.title = "Café/Bar".into();
    p.tracks[1].text.performer = "Guest Performer".into();
    p.tracks[2].text.message = "Example message".into();
    let sub = p.tracks[1].start + 75;
    p.tracks[1].indexes.push(sub);
    p.tracks[2].copy_permitted = true;
    p.tracks[2].pre_emphasis = true;
    (p, samples)
}

fn chunks(path: &Path) -> Vec<([u8; 4], Vec<u8>)> {
    let b = fs::read(path).unwrap();
    let be = &b[0..4] == b"FORM";
    let mut out = Vec::new();
    let mut i = 12;
    while i + 8 <= b.len() {
        let id: [u8; 4] = b[i..i + 4].try_into().unwrap();
        let raw: [u8; 4] = b[i + 4..i + 8].try_into().unwrap();
        let len = if be {
            u32::from_be_bytes(raw)
        } else {
            u32::from_le_bytes(raw)
        } as usize;
        out.push((id, b[i + 8..(i + 8 + len).min(b.len())].to_vec()));
        i += 8 + len + (len & 1);
    }
    out
}

fn chunk<'a>(chunks: &'a [([u8; 4], Vec<u8>)], id: &[u8; 4]) -> &'a [u8] {
    &chunks
        .iter()
        .find(|(i, _)| i == id)
        .unwrap_or_else(|| panic!("no {} chunk", String::from_utf8_lossy(id)))
        .1
}

fn read_pcm(path: &Path) -> (pcm::PcmLayout, Vec<f32>) {
    let layout = pcm::probe(path).unwrap().unwrap();
    let mut r = PcmReader::open(path, layout.clone(), ChannelMap::Both).unwrap();
    let mut buf = vec![0f32; layout.frames as usize * 2];
    r.read(0, &mut buf).unwrap();
    (layout, buf)
}

fn ints(samples: &[f32]) -> Vec<i32> {
    samples.iter().map(|s| (s * 32_768.0) as i32).collect()
}

#[test]
fn wav_tracks_are_bit_exact_and_tagged() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut p, samples) = album(tmp.path());
    let cover = tmp.path().join("cover.png");
    png(&cover);
    p.album.cover = Some(cover);
    p.album.tags.publisher = "Example Records".into();
    p.album.tags.copyright = "2026 Example Records".into();
    p.album.tags.language = "eng".into();
    let t = &mut p.tracks[1].tags;
    t.subtitle = "Live".into();
    t.conductor = "Example Conductor".into();
    t.lyricist = "Example Lyricist".into();
    t.publisher = "Other Records".into();
    t.bpm = "120".into();
    t.key = "Am".into();
    t.lyrics = "Line one\nLine two\n".into();
    t.original_year = "1999".into();
    let out = tmp.path().join("out");
    let opts = AudioExportOptions::default();
    let paths = export_tracks(&p, &out, &opts, &mut |_| true).unwrap();
    let names: Vec<_> = paths
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
        .collect();
    assert_eq!(
        names,
        ["01 First, _Quoted_.wav", "02 Café_Bar.wav", "03 Song 3.wav"]
    );

    let disc = p.disc();
    for (i, path) in paths.iter().enumerate() {
        let (layout, data) = read_pcm(path);
        assert_eq!((layout.sample_rate, layout.bits), (44_100, 16));
        let to = disc.tracks.get(i + 1).map_or(disc.lead_out, |t| t.start);
        let from = disc.tracks[i].start;
        assert_eq!(layout.frames, (to - from) as u64 * SAMPLES_PER_FRAME);
        // The clip's samples appear unchanged at their offset in the file.
        let clip = &p.clips[i];
        let at = (clip.position - from as u64 * SAMPLES_PER_FRAME) as usize * 2;
        let got = ints(&data[at..at + samples[i].len()]);
        assert_eq!(got, samples[i], "track {}", i + 1);
        assert!(data[..at].iter().all(|s| *s == 0.0));
    }

    let c = chunks(&paths[1]);
    let ids: Vec<String> = c
        .iter()
        .map(|(id, _)| String::from_utf8_lossy(id).to_string())
        .collect();
    assert_eq!(
        ids,
        ["JUNK", "fmt ", "bext", "axml", "LIST", "id3 ", "data"]
    );
    let bext = chunk(&c, b"bext");
    assert!(bext.starts_with(b"Guest Performer - Caf?/Bar\0"));
    assert_eq!(&bext[256..266], b"Wyvern DDP");
    let time_ref = u64::from_le_bytes(bext[338..346].try_into().unwrap());
    assert_eq!(time_ref, disc.tracks[1].start as u64 * SAMPLES_PER_FRAME);
    let axml = String::from_utf8(chunk(&c, b"axml").to_vec()).unwrap();
    assert!(axml.contains("<dc:identifier>ISRC:GBXYZ2600002</dc:identifier>"));
    let info = chunk(&c, b"LIST");
    assert!(info.starts_with(b"INFO"));
    let info = String::from_utf8_lossy(info);
    for s in [
        "INAM",
        "Café/Bar",
        "IART",
        "Guest Performer",
        "IPRD",
        "Example Album",
        "IGNR",
        "Jazz",
        "IWRI",
        "Example Writer",
        "ICOP",
        "2026 Example Records",
        "ILNG",
        "eng",
        "ITRK",
    ] {
        assert!(info.contains(s), "{s} missing from INFO");
    }
    let tag = id3::Tag::read_from2(std::io::Cursor::new(chunk(&c, b"id3 "))).unwrap();
    use id3::TagLike;
    assert_eq!(tag.title(), Some("Café/Bar"));
    assert_eq!(tag.artist(), Some("Guest Performer"));
    assert_eq!(tag.album_artist(), Some("Example Artist"));
    assert_eq!(tag.track(), Some(2));
    assert_eq!(tag.total_tracks(), Some(3));
    assert_eq!(
        tag.get("TSRC").unwrap().content().text(),
        Some("GBXYZ2600002")
    );
    assert_eq!(tag.pictures().count(), 1);
    assert!(
        tag.extended_texts()
            .any(|t| t.description == "BARCODE" && t.value == "4006381333931")
    );
    // Track tags win over the album's, which fill the gaps.
    let text =
        |t: &id3::Tag, id: &str| t.get(id).and_then(|f| f.content().text()).map(String::from);
    for (id, value) in [
        ("TIT3", "Live"),
        ("TPE3", "Example Conductor"),
        ("TEXT", "Example Lyricist"),
        ("TPUB", "Other Records"),
        ("TCOP", "2026 Example Records"),
        ("TBPM", "120"),
        ("TKEY", "Am"),
        ("TLAN", "eng"),
        ("TDOR", "1999"),
    ] {
        assert_eq!(text(&tag, id).as_deref(), Some(value), "{id}");
    }
    let lyrics = tag.lyrics().next().unwrap();
    assert_eq!(
        (lyrics.lang.as_str(), lyrics.text.as_str()),
        ("eng", "Line one\nLine two")
    );
    // Track 1 has no tags of its own and takes the album's.
    let first =
        id3::Tag::read_from2(std::io::Cursor::new(chunk(&chunks(&paths[0]), b"id3 "))).unwrap();
    assert_eq!(text(&first, "TPUB").as_deref(), Some("Example Records"));
    assert_eq!(text(&first, "TEXT").as_deref(), Some("Example Writer"));
    assert!(first.get("TIT3").is_none() && first.lyrics().next().is_none());
}

#[test]
fn pregap_options_change_the_region() {
    let tmp = tempfile::tempdir().unwrap();
    let (p, _) = album(tmp.path());
    let disc = p.disc();
    let opts = AudioExportOptions {
        include_own_pregap: true,
        include_next_pregap: false,
        write_bwf: false,
        write_id3: false,
        write_riff_info: false,
        ..Default::default()
    };
    let path = tmp.path().join("t2.wav");
    export_track(&p, 1, &path, &opts, &mut |_| true).unwrap();
    let (layout, _) = read_pcm(&path);
    let t = &disc.tracks[1];
    assert_eq!(
        layout.frames,
        (disc.track_end(1) - t.pregap.unwrap()) as u64 * SAMPLES_PER_FRAME
    );
    let ids: Vec<_> = chunks(&path).into_iter().map(|(id, _)| id).collect();
    assert_eq!(ids, [*b"JUNK", *b"fmt ", *b"data"]);
}

#[test]
fn resampled_aiff_and_float_wav() {
    let tmp = tempfile::tempdir().unwrap();
    let (p, _) = album(tmp.path());
    let disc = p.disc();
    let len = (disc.lead_out - disc.tracks[0].start) as u64 * SAMPLES_PER_FRAME;

    let aiff = tmp.path().join("disc.aif");
    let opts = AudioExportOptions {
        format: AudioFormat::Aiff,
        sample_rate: 48_000,
        bit_depth: 24,
        ..Default::default()
    };
    export_whole_disc(&p, &aiff, &opts, &mut |_| true).unwrap();
    let (layout, data) = read_pcm(&aiff);
    assert_eq!(
        (layout.format, layout.sample_rate, layout.bits),
        ("AIFF", 48_000, 24)
    );
    assert_eq!(layout.frames, len * 48_000 / 44_100);
    // Away from the clip edges, where the filter rings, the sine keeps its level.
    let mid = (p.clips[0].position as usize - 150 * 588) * 48_000 / 44_100 + 48_000;
    let peak = data[2 * mid..2 * (mid + 96_000)]
        .iter()
        .fold(0f32, |m, s| m.max(s.abs()));
    assert!((0.495..0.505).contains(&peak), "{peak}");
    let c = chunks(&aiff);
    let tag = id3::Tag::read_from2(std::io::Cursor::new(chunk(&c, b"ID3 "))).unwrap();
    use id3::TagLike;
    assert_eq!(tag.title(), Some("Example Album"));

    let wav = tmp.path().join("disc.wav");
    let opts = AudioExportOptions {
        sample_rate: 96_000,
        bit_depth: 32,
        ..Default::default()
    };
    export_whole_disc(&p, &wav, &opts, &mut |_| true).unwrap();
    let (layout, _) = read_pcm(&wav);
    assert_eq!(layout.encoding, Encoding::Float);
    assert_eq!(layout.frames, len * 96_000 / 44_100);
}

fn decode_flac(path: &Path) -> (u32, Vec<i32>) {
    let mss = MediaSourceStream::new(Box::new(fs::File::open(path).unwrap()), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("flac");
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
        .make_audio_decoder(params, &AudioDecoderOptions::default().verify(true))
        .unwrap();
    let mut out = Vec::new();
    let mut buf = Vec::<i32>::new();
    while let Ok(Some(packet)) = format.next_packet() {
        let audio = dec.decode(&packet).unwrap();
        audio.copy_to_vec_interleaved(&mut buf);
        out.extend(buf.iter().map(|s| s >> 16));
    }
    (rate, out)
}

fn flac_comments(path: &Path) -> (Vec<String>, bool) {
    let b = fs::read(path).unwrap();
    assert_eq!(&b[0..4], b"fLaC");
    let (mut i, mut comments, mut picture) = (4, Vec::new(), false);
    loop {
        let kind = b[i] & 0x7F;
        let last = b[i] & 0x80 != 0;
        let len = u32::from_be_bytes([0, b[i + 1], b[i + 2], b[i + 3]]) as usize;
        let body = &b[i + 4..i + 4 + len];
        if kind == 4 {
            let vendor = u32::from_le_bytes(body[0..4].try_into().unwrap()) as usize;
            let mut j = 8 + vendor;
            while j < body.len() {
                let n = u32::from_le_bytes(body[j..j + 4].try_into().unwrap()) as usize;
                comments.push(String::from_utf8(body[j + 4..j + 4 + n].to_vec()).unwrap());
                j += 4 + n;
            }
        }
        picture |= kind == 6;
        i += 4 + len;
        if last {
            return (comments, picture);
        }
    }
}

#[test]
fn flac_is_lossless_with_vorbis_comments() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut p, _) = album(tmp.path());
    let cover = tmp.path().join("cover.png");
    png(&cover);
    p.album.cover = Some(cover);
    p.album.tags.publisher = "Example Records".into();
    p.tracks[2].tags.mood = "Calm".into();
    p.tracks[2].tags.content_group = "Example Group".into();
    p.tracks[2].tags.original_artist = "Example Original".into();
    let wav = tmp.path().join("t3.wav");
    let flac = tmp.path().join("t3.flac");
    export_track(&p, 2, &wav, &AudioExportOptions::default(), &mut |_| true).unwrap();
    let opts = AudioExportOptions {
        format: AudioFormat::Flac,
        ..Default::default()
    };
    export_track(&p, 2, &flac, &opts, &mut |_| true).unwrap();
    let (_, pcm) = read_pcm(&wav);
    let (rate, decoded) = decode_flac(&flac);
    assert_eq!(rate, 44_100);
    assert_eq!(decoded, ints(&pcm));
    let (comments, picture) = flac_comments(&flac);
    for c in [
        "TITLE=Song 3",
        "ARTIST=Example Artist",
        "ISRC=GBXYZ2600003",
        "TRACKNUMBER=3",
        "TRACKTOTAL=3",
        "COMMENT=Example message",
        "BARCODE=4006381333931",
        "GENRE=Jazz",
        "LYRICIST=Example Writer",
        "PUBLISHER=Example Records",
        "MOOD=Calm",
        "GROUPING=Example Group",
        "ORIGINALARTIST=Example Original",
    ] {
        assert!(comments.iter().any(|x| x == c), "{c} missing: {comments:?}");
    }
    assert!(picture);

    // Every compression level decodes to the same samples.
    let mut sizes = Vec::new();
    for flac_level in [0, 5, 8] {
        let path = tmp.path().join(format!("level{flac_level}.flac"));
        let level = AudioExportOptions {
            flac_level,
            include_cover: false,
            ..opts.clone()
        };
        export_track(&p, 2, &path, &level, &mut |_| true).unwrap();
        assert_eq!(decode_flac(&path).1, ints(&pcm), "level {flac_level}");
        sizes.push(fs::metadata(&path).unwrap().len());
    }
    assert!(sizes[0] > sizes[1], "{sizes:?}");
    let level9 = AudioExportOptions {
        flac_level: 9,
        ..opts.clone()
    };
    assert!(export_track(&p, 2, &flac, &level9, &mut |_| true).is_err());

    let bad = AudioExportOptions {
        bit_depth: 32,
        ..opts
    };
    assert!(export_track(&p, 2, &flac, &bad, &mut |_| true).is_err());
}

#[test]
fn cancelling_leaves_no_file() {
    let tmp = tempfile::tempdir().unwrap();
    let (p, _) = album(tmp.path());
    let path = tmp.path().join("x.wav");
    let r = export_whole_disc(&p, &path, &AudioExportOptions::default(), &mut |_| false);
    assert!(matches!(r, Err(Error::Cancelled)));
    assert!(!path.exists());
    assert!(!tmp.path().join("x.wav.partial").exists());
}

#[test]
fn file_name_templates() {
    let tmp = tempfile::tempdir().unwrap();
    let (p, _) = album(tmp.path());
    let opts = AudioExportOptions {
        format: AudioFormat::Flac,
        filename_template:
            "{album_performer} - {album} - {track} {performer} {isrc} {upc} {rate} {bits} {unknown}"
                .into(),
        ..Default::default()
    };
    assert_eq!(
        render_filename(&p, 1, &opts),
        "Example Artist - Example Album - 2 Guest Performer GBXYZ2600002 4006381333931 44100 16 {unknown}.flac"
    );
    let opts = AudioExportOptions {
        filename_template: "{track:03}. {title}?".into(),
        ..Default::default()
    };
    assert_eq!(render_filename(&p, 0, &opts), "001. First, _Quoted__.wav");
    let opts = AudioExportOptions {
        filename_template: "{isrc:x}".into(),
        ..Default::default()
    };
    let mut q = p.clone();
    q.tracks[0].isrc.clear();
    assert_eq!(render_filename(&q, 0, &opts), "Track 01.wav");
}

#[test]
fn multi_cd_exports_count_tracks_per_cd() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut p, samples) = album(tmp.path());
    p.start_disc_at(1);
    p.tracks[1].new_disc.as_mut().unwrap().text.title = "Second Disc".into();
    let opts = AudioExportOptions {
        filename_template: "{disc}-{track:02} {album}".into(),
        write_bwf: false,
        write_id3: false,
        write_riff_info: false,
        ..Default::default()
    };
    assert_eq!(render_filename(&p, 2, &opts), "2-02 Second Disc.wav");
    let whole = AudioExportOptions {
        filename_template: "{project} {disc_track:02} ({disc}-{track})".into(),
        project_name: "Example Project".into(),
        ..opts.clone()
    };
    assert_eq!(
        render_filename(&p, 2, &whole),
        "Example Project 03 (2-2).wav"
    );
    let files = export_tracks(&p, &tmp.path().join("out"), &opts, &mut |_| true).unwrap();
    let names: Vec<String> = files
        .iter()
        .map(|f| f.file_name().unwrap().to_string_lossy().into())
        .collect();
    assert_eq!(
        names,
        [
            "1-01 Example Album.wav",
            "2-01 Second Disc.wav",
            "2-02 Second Disc.wav"
        ]
    );
    let only = AudioExportOptions {
        only: vec![1, 2],
        ..whole
    };
    let chosen = export_tracks(&p, &tmp.path().join("whole"), &only, &mut |_| true).unwrap();
    let names: Vec<String> = chosen
        .iter()
        .map(|f| f.file_name().unwrap().to_string_lossy().into())
        .collect();
    assert_eq!(
        names,
        [
            "Example Project 02 (2-1).wav",
            "Example Project 03 (2-2).wav"
        ]
    );
    // CD 2's first track is its own audio from index 01, bit-exact.
    let (_, got) = read_pcm(&files[1]);
    let at = (p.clips[1].position - p.tracks[1].start as u64 * SAMPLES_PER_FRAME) as usize * 2;
    assert_eq!(ints(&got[at..at + samples[1].len()]), samples[1]);

    let csv = table_csv(&p);
    let lines: Vec<&str> = csv.split("\r\n").collect();
    assert!(lines[0].starts_with("CD,Track,Index,"));
    assert!(lines[1].starts_with("1,Album,"));
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("2,Album,") && l.contains("Second Disc"))
    );
    assert!(lines.contains(&"2,01,00,00:00:00,00:02:00,,,,,,,,"));
}

#[test]
fn hidden_track_audio_is_exported_with_track_one() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut p, samples) = album(tmp.path());
    p.tracks.remove(0);
    p.tracks[0].pregap = Some(0);
    p.tracks[0].hidden_audio = true;
    let opts = AudioExportOptions {
        write_bwf: false,
        write_id3: false,
        write_riff_info: false,
        ..Default::default()
    };
    let path = tmp.path().join("t1.wav");
    export_track(&p, 0, &path, &opts, &mut |_| true).unwrap();
    let (layout, got) = read_pcm(&path);
    let disc = p.disc();
    assert_eq!(
        layout.frames,
        (disc.tracks[1].start - FIRST_PREGAP) as u64 * SAMPLES_PER_FRAME
    );
    let at = (p.clips[0].position - FIRST_PREGAP as u64 * SAMPLES_PER_FRAME) as usize * 2;
    assert_eq!(ints(&got[at..at + samples[0].len()]), samples[0]);
}

#[test]
fn csv_table() {
    let tmp = tempfile::tempdir().unwrap();
    let (p, _) = album(tmp.path());
    let csv = table_csv(&p);
    let lines: Vec<&str> = csv.split("\r\n").collect();
    assert_eq!(
        lines[0],
        "Track,Index,CD Time,Duration,UPC/EAN,ISRC,Title,Performer,Songwriter,Composer,Arranger,Message"
    );
    assert!(lines[1].starts_with("Album,,,"));
    assert!(lines[1].contains(",4006381333931,,Example Album,Example Artist,,Example Composer,,"));
    assert_eq!(lines[2], "01,00,00:00:00,00:02:00,,,,,,,,");
    assert!(lines[3].starts_with("01,01,00:02:00,"));
    assert!(lines[3].contains(",GBXYZ2600001,\"First, \"\"Quoted\"\"\",,Example Writer,"));
    // Track 2 has index 00, 01 and 02.
    assert!(lines[4].starts_with("02,00,"));
    assert!(lines[5].starts_with("02,01,"));
    assert!(lines[6].starts_with("02,02,"));
    assert_eq!(lines.len(), 2 + 7 + 1);
}

#[test]
fn cue_round_trip() {
    let tmp = tempfile::tempdir().unwrap();
    let (p, _) = album(tmp.path());
    let cue_path = tmp.path().join("image").join("Example Album.cue");
    fs::create_dir_all(cue_path.parent().unwrap()).unwrap();
    let wav =
        cue::export_cue_with_audio(&p, &cue_path, &AudioExportOptions::default(), &mut |_| true)
            .unwrap();
    assert_eq!(wav.file_name().unwrap(), "Example Album.wav");
    let text = fs::read_to_string(&cue_path).unwrap();
    assert!(text.contains("CATALOG 4006381333931\r\n"));
    assert!(text.contains("FILE \"Example Album.wav\" WAVE\r\n"));
    assert!(text.contains("    FLAGS DCP PRE\r\n"));
    assert!(text.contains("REM GENRE \"Jazz\""));
    assert!(text.contains("    TITLE \"First, 'Quoted'\"\r\n"));

    let mut q = cue::import_cue(
        &cue_path,
        &ImportOptions::default(),
        &tmp.path().join("cache"),
        &mut |_| true,
    )
    .unwrap();
    // Cue sheets cannot hold double quotes.
    q.tracks[0].text.title = p.tracks[0].text.title.clone();
    assert_eq!(q.disc(), p.disc());
    assert_eq!(q.clips.len(), 1);

    // The re-imported image renders the same audio.
    let a = tmp.path().join("ddp-a");
    let b = tmp.path().join("ddp-b");
    write_ddp(&p, &a, &ddp::WriteOptions::default(), &mut |_| true).unwrap();
    write_ddp(&q, &b, &ddp::WriteOptions::default(), &mut |_| true).unwrap();
    assert!(
        fs::read(a.join(ddp::IMAGE_FILE)).unwrap() == fs::read(b.join(ddp::IMAGE_FILE)).unwrap()
    );

    // A longer first pregap (hidden track audio) starts the file at 00:02:00 with INDEX 00.
    let mut h = p.clone();
    h.tracks[0].start += 10;
    h.tracks[0].text.title = "Hidden".into();
    let text = cue::export_cue(&h, "Example Album.wav");
    assert!(text.contains("    INDEX 00 00:00:00\r\n    INDEX 01 00:00:10\r\n"));
    let hidden = cue_path.with_file_name("hidden.cue");
    fs::write(&hidden, text).unwrap();
    let q = cue::import_cue(
        &hidden,
        &ImportOptions::default(),
        &tmp.path().join("cache"),
        &mut |_| true,
    )
    .unwrap();
    assert_eq!(q.disc(), h.disc());
}

#[test]
fn cue_import_of_many_files_and_gaps() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    write_wav(&dir.join("first track.wav"), 44_100, 588 * 900, 1);
    // Raw CD audio, little- and big-endian, of 400 frames each.
    let raw: Vec<u8> = (0..588 * 400 * 2)
        .flat_map(|i: i32| ((i % 1000) as i16).to_le_bytes())
        .collect();
    fs::write(dir.join("two.bin"), &raw).unwrap();
    let swapped: Vec<u8> = raw.chunks(2).flat_map(|b| [b[1], b[0]]).collect();
    fs::write(dir.join("three.bin"), &swapped).unwrap();
    let mut sheet = b"REM GENRE Rock\r\nPERFORMER \"Example Ensemble\"\r\nTITLE \"Caf".to_vec();
    sheet.push(0xE9); // Latin-1
    sheet.extend_from_slice(
        b"\"\r\nCDTEXTFILE \"x.cdt\"\r\n\
FILE first track.wav WAVE\r\n  TRACK 01 AUDIO\r\n    INDEX 01 00:00:00\r\n    INDEX 02 00:01:00\r\n\
  TRACK 02 AUDIO\r\n    TITLE \"Second\"\r\n    PREGAP 00:01:00\r\n    INDEX 01 00:06:00\r\n    POSTGAP 00:00:10\r\n\
FILE \"two.bin\" BINARY\r\n  TRACK 03 AUDIO\r\n    INDEX 00 00:00:00\r\n    INDEX 01 00:00:50\r\n\
FILE \"three.bin\" MOTOROLA\r\n  TRACK 04 AUDIO\r\n    FLAGS DCP\r\n    ISRC GBXYZ2600004\r\n    INDEX 01 00:00:00\r\n",
    );
    let cue_path = dir.join("sheet.cue");
    fs::write(&cue_path, &sheet).unwrap();
    let parsed = cue::parse_cue(&cue::decode_text(&sheet)).unwrap();
    assert_eq!(parsed.files[0].name, "first track.wav");
    assert_eq!(parsed.warnings.len(), 1);

    let p = cue::import_cue(
        &cue_path,
        &ImportOptions::default(),
        &dir.join("cache"),
        &mut |_| true,
    )
    .unwrap();
    assert_eq!(p.album.text.title, "Café");
    assert_eq!(p.album.genre.as_ref().unwrap().code, 23);
    let starts: Vec<u32> = p.tracks.iter().map(|t| t.start).collect();
    // File 1 at 150; 75 frames of PREGAP silence before track 2 (file time 6 s); 10 frames of
    // POSTGAP silence after it.
    let gaps = 75 + 10;
    assert_eq!(
        starts,
        [
            150,
            150 + 450 + 75,
            150 + 900 + gaps + 50,
            150 + 900 + gaps + 400
        ]
    );
    assert_eq!(p.tracks[0].indexes, [225]);
    assert_eq!(p.tracks[1].pregap, Some(150 + 450));
    assert_eq!(p.tracks[2].pregap, Some(150 + 900 + gaps));
    assert_eq!(p.tracks[3].pregap, None);
    assert!(p.tracks[3].copy_permitted);
    assert_eq!(p.tracks[0].text.title, "");
    assert_eq!(p.tracks[2].text.title, "two");
    assert_eq!(p.end, 150 + 900 + gaps + 800);
    // File 1 is cut where the pregap silence goes.
    assert_eq!(p.clips.len(), 4);
    assert_eq!(
        p.clips[1].position,
        (150 + 450 + 75) as u64 * SAMPLES_PER_FRAME
    );

    // Both raw files play the same audio.
    let out = dir.join("ddp");
    write_ddp(&p, &out, &ddp::WriteOptions::default(), &mut |_| true).unwrap();
    let image = fs::read(out.join(ddp::IMAGE_FILE)).unwrap();
    let at = |f: u32| f as usize * 2352;
    let two = at(150 + 900 + gaps);
    let three = at(150 + 900 + gaps + 400);
    assert_eq!(&image[two..two + raw.len()], &raw[..]);
    assert_eq!(&image[three..three + raw.len()], &raw[..]);
}

#[test]
fn backup_copies_audio_and_rewrites_paths() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut p, _) = album(tmp.path());
    // A second file with the same name from another folder.
    let other = tmp.path().join("other");
    fs::create_dir(&other).unwrap();
    let dup = other.join("01_Song_1.wav");
    write_wav(&dup, 44_100, 44_100, 9);
    wyvern_core::import::load_source(
        &mut p,
        &dup,
        ChannelMap::Both,
        &tmp.path().join("cache"),
        &mut |_| true,
    )
    .unwrap();
    let cover = tmp.path().join("cover.png");
    png(&cover);
    p.album.cover = Some(cover);

    let busy = tmp.path().join("busy");
    fs::create_dir(&busy).unwrap();
    fs::write(busy.join("x"), "x").unwrap();
    assert!(backup_project(&p, "Album", &busy, &mut |_| true).is_err());

    let dir = tmp.path().join("backup");
    let path = backup_project(&p, "Example: Album", &dir, &mut |_| true).unwrap();
    assert_eq!(path, dir.join("Example_ Album.wyvern"));
    let json = fs::read_to_string(&path).unwrap();
    assert!(json.contains("\"Audio/01_Song_1 (2).wav\""), "{json}");
    let q = Project::load(&path).unwrap();
    for (a, b) in p.sources.iter().zip(&q.sources) {
        assert!(b.path.starts_with(dir.join("Audio")));
        assert_eq!(fs::read(&a.path).unwrap(), fs::read(&b.path).unwrap());
    }
    assert!(q.album.cover.unwrap().starts_with(dir.join("Audio")));
    assert_eq!(q.tracks, p.tracks);
}

#[test]
fn zip_of_a_ddp_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("EXAMPLE_DDP");
    fs::create_dir_all(dir.join("sub")).unwrap();
    let big: Vec<u8> = (0..3_000_000u32).map(|i| (i * 7 % 251) as u8).collect();
    fs::write(dir.join("IMAGE.DAT"), &big).unwrap();
    fs::write(dir.join("DDPID"), b"DDP 2.00").unwrap();
    fs::write(dir.join("sub").join("note.txt"), b"hello").unwrap();
    let zip_path = tmp.path().join("EXAMPLE_DDP.zip");
    zip_folder(&dir, &zip_path, &mut |_| true).unwrap();

    let mut z = zip::ZipArchive::new(fs::File::open(&zip_path).unwrap()).unwrap();
    let mut names: Vec<String> = z.file_names().map(|n| n.unwrap().to_string()).collect();
    names.sort();
    assert_eq!(
        names,
        [
            "EXAMPLE_DDP/DDPID",
            "EXAMPLE_DDP/IMAGE.DAT",
            "EXAMPLE_DDP/sub/note.txt"
        ]
    );
    let mut f = z.by_name("EXAMPLE_DDP/IMAGE.DAT").unwrap();
    assert_eq!(f.compression(), zip::CompressionMethod::Stored);
    let mut back = Vec::new();
    std::io::Read::read_to_end(&mut f, &mut back).unwrap();
    assert!(back == big);
}

/// Writes a long PQ sheet; set WYVERN_PQ_OUT to keep a copy for viewing.
#[test]
fn pq_sheet_pdf() {
    let tmp = tempfile::tempdir().unwrap();
    let mut p = Project::default();
    p.album.text.title = "Example Album With A Rather Long Title".into();
    p.album.text.performer = "Example Artist".into();
    p.album.upc = "4006381333931".into();
    let mut f = FIRST_PREGAP;
    for i in 0..45u32 {
        let pregap = (i > 0).then_some(f);
        if i > 0 {
            f += 75;
        }
        let start = f;
        let indexes = if i % 7 == 3 {
            vec![start + 1500]
        } else {
            vec![]
        };
        f += 9000 + i * 37;
        p.tracks.push(Track {
            id: i as u64 + 10,
            pregap,
            start,
            indexes,
            isrc: format!("GBXYZ26{:05}", i + 1),
            copy_permitted: i % 5 == 0,
            pre_emphasis: i % 9 == 0,
            text: wyvern_core::cdtext::TextFields {
                title: if i == 4 {
                    "A Very Long Song Title That Will Not Fit In The Column Of The Table At All"
                        .into()
                } else {
                    format!("Example Song Nº {} – “Ünïcødé”", i + 1)
                },
                performer: if i % 4 == 0 {
                    "Guest Performer".into()
                } else {
                    String::new()
                },
                ..Default::default()
            },
            ..Default::default()
        });
    }
    p.end = f + 60;
    let logo = tmp.path().join("logo.png");
    png(&logo);
    let opts = PqSheetOptions {
        logo: Some(logo),
        logo_height_mm: 20.0,
        custom_text: "Prepared by: Example Mastering\nCatalogue EX-001".into(),
        created_by: "Wyvern DDP test".into(),
        disc_number: None,
    };

    let out = std::env::var_os("WYVERN_PQ_OUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| tmp.path().join("PQ.pdf"));
    write_pq_sheet(&p, &out, &opts).unwrap();
    let pdf = fs::read(&out).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    let count = |pat: &[u8]| pdf.windows(pat.len()).filter(|w| *w == pat).count();
    let pages = count(b"/Type /Page") - count(b"/Type /Pages");
    assert!(pages >= 3, "{pages} pages");
}

#[test]
fn only_the_chosen_tracks_are_exported() {
    let tmp = tempfile::tempdir().unwrap();
    let (p, _) = album(tmp.path());
    let opts = AudioExportOptions {
        only: vec![1],
        ..Default::default()
    };
    let paths = export_tracks(&p, &tmp.path().join("out"), &opts, &mut |_| true).unwrap();
    let names: Vec<_> = paths
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
        .collect();
    assert_eq!(names, ["02 Café_Bar.wav"]);
}
