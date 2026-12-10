use std::fs;
use std::path::{Path, PathBuf};

use super::write::pq_descriptor;
use super::*;
use crate::cdtext;

fn fixtures(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// Copies metadata fixtures into a temporary folder with a silent IMAGE.DAT of the right size.
fn fixture_set(name: &str, image_sectors: u64) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for e in fs::read_dir(fixtures(name)).unwrap().flatten() {
        fs::copy(e.path(), dir.path().join(e.file_name())).unwrap();
    }
    let f = fs::File::create(dir.path().join(IMAGE_FILE)).unwrap();
    f.set_len(image_sectors * 2352).unwrap();
    dir
}

struct Silence;
impl SampleSource for Silence {
    fn read(&mut self, out: &mut [i16]) -> crate::Result<()> {
        out.fill(0);
        Ok(())
    }
}

#[test]
fn reads_hofa_fileset() {
    let dir = fixture_set("hofa", 6468);
    let img = read(dir.path()).unwrap();
    assert_eq!(img.version(), "DDP 2.00");
    assert_eq!(img.upc().as_deref(), Some("4006381333931"));
    let disc = img.disc().unwrap();
    assert_eq!(disc.tracks.len(), 4);
    assert_eq!(disc.lead_out, 6468);
    let t1 = &disc.tracks[0];
    assert_eq!(
        (t1.pregap, t1.start, t1.indexes.as_slice()),
        (None, 150, &[642][..])
    );
    assert_eq!(t1.isrc.as_deref(), Some("GBXYZ2600001"));
    let t2 = &disc.tracks[1];
    assert_eq!((t2.pregap, t2.start), (Some(1685), 1817));
    let text = disc.cdtext.unwrap();
    assert_eq!(text.album.title, "Wyvern Test Album");
    assert_eq!(text.album.performer, "Example Ensemble");
    assert_eq!(text.tracks[0].performer, "Example Soloist");
    assert_eq!(text.tracks[3].title, "Tremolo Coda");
    assert_eq!(text.tracks[3].performer, "");
}

#[test]
fn reads_cue2ddp_fileset() {
    let dir = fixture_set("cue2ddp", 2100);
    let disc = read(dir.path()).unwrap().disc().unwrap();
    assert_eq!(disc.tracks.len(), 3);
    assert_eq!(disc.lead_out, 2100);
    let t = &disc.tracks;
    assert_eq!((t[0].start, t[0].indexes.as_slice()), (150, &[525][..]));
    assert_eq!(
        (t[1].pregap, t[1].start, t[1].copy_permitted),
        (None, 900, true)
    );
    assert_eq!((t[2].pregap, t[2].start), (Some(1350), 1500));
    assert_eq!(t[1].isrc.as_deref(), Some("GBXYZ2600012"));
    // cue2ddp only puts the UPC/EAN on the first PQ entry.
    assert_eq!(disc.upc.as_deref(), Some("4006381333931"));
    let text = disc.cdtext.unwrap();
    assert_eq!(text.tracks[2].performer, "Guest");
    assert_eq!(text.tracks[2].songwriter, "Writer");
}

/// Re-encoding the CD-Text of both reference filesets reproduces them byte for byte.
#[test]
fn cdtext_matches_references() {
    for name in ["hofa", "cue2ddp"] {
        let original = fs::read(fixtures(name).join(CDTEXT_FILE)).unwrap();
        let decoded = cdtext::decode(&original).unwrap();
        assert!(decoded.bad_crc.is_empty(), "{name}");
        assert_eq!(cdtext::encode(&decoded.text).unwrap(), original, "{name}");
    }
}

/// Writing the reference disc reproduces HOFA's PQ descriptor, map stream and CD-Text.
#[test]
fn writer_matches_hofa_descriptors() {
    let src = fixture_set("hofa", 6468);
    let disc = read(src.path()).unwrap().disc().unwrap();
    assert_eq!(
        pq_descriptor(&disc, true),
        fs::read(fixtures("hofa").join(PQ_FILE)).unwrap()
    );

    let out = tempfile::tempdir().unwrap();
    let written = write(
        out.path(),
        &disc,
        &mut Silence,
        &WriteOptions::default(),
        &mut |_| true,
    )
    .unwrap();
    for f in [DDPMS_FILE, PQ_FILE, CDTEXT_FILE] {
        assert_eq!(
            fs::read(out.path().join(f)).unwrap(),
            fs::read(fixtures("hofa").join(f)).unwrap(),
            "{f} differs"
        );
    }
    assert_eq!(
        fs::metadata(out.path().join(IMAGE_FILE)).unwrap().len(),
        6468 * 2352
    );
    assert_eq!(written.files.len(), 5);

    let (report, _) = verify(out.path(), &mut |_| {});
    let errors: Vec<_> = report.errors().collect();
    assert!(errors.is_empty(), "{errors:?}");
    let sums = fs::read_to_string(out.path().join(DEFAULT_CHECKSUM_FILE)).unwrap();
    assert_eq!(sums.lines().count(), 5);
    assert!(sums.lines().all(|l| l.len() > 34 && &l[32..34] == " *"));
}

#[test]
fn ddpid_layout() {
    let src = fixture_set("cue2ddp", 2100);
    let disc = read(src.path()).unwrap().disc().unwrap();
    let out = tempfile::tempdir().unwrap();
    let opts = WriteOptions {
        master_id: "WYVERN-TEST".into(),
        ..Default::default()
    };
    write(out.path(), &disc, &mut Silence, &opts, &mut |_| true).unwrap();
    let id = fs::read(out.path().join(DDPID_FILE)).unwrap();
    assert_eq!(id.len(), 128);
    assert_eq!(&id[0..8], b"DDP 2.00");
    assert_eq!(&id[8..21], b"4006381333931");
    assert_eq!(&id[38..49], b"WYVERN-TEST");
    assert_eq!(&id[87..89], b"CD");
    let img = read(out.path()).unwrap();
    assert_eq!(img.id.get("MID"), "WYVERN-TEST");
}

#[test]
fn verify_detects_corruption() {
    let src = fixture_set("cue2ddp", 2100);
    let disc = read(src.path()).unwrap().disc().unwrap();
    let out = tempfile::tempdir().unwrap();
    write(
        out.path(),
        &disc,
        &mut Silence,
        &WriteOptions::default(),
        &mut |_| true,
    )
    .unwrap();

    // Flip one audio byte: the MD5 check must fail.
    let image = out.path().join(IMAGE_FILE);
    let mut data = fs::read(&image).unwrap();
    data[1000] ^= 1;
    fs::write(&image, &data).unwrap();
    let (report, _) = verify(out.path(), &mut |_| {});
    assert!(report.errors().any(|f| f.message.contains("MD5 IMAGE.DAT")));

    // Truncate the audio: the length no longer matches the map stream.
    fs::write(&image, &data[..data.len() - 2352]).unwrap();
    let (report, _) = verify(out.path(), &mut |_| {});
    assert!(report.errors().any(|f| f.message.contains("DDPMS says")));
}

#[test]
fn refuses_invalid_disc_and_existing_fileset() {
    let src = fixture_set("cue2ddp", 2100);
    let mut disc = read(src.path()).unwrap().disc().unwrap();
    let out = tempfile::tempdir().unwrap();
    write(
        out.path(),
        &disc,
        &mut Silence,
        &WriteOptions::default(),
        &mut |_| true,
    )
    .unwrap();
    assert!(
        write(
            out.path(),
            &disc,
            &mut Silence,
            &WriteOptions::default(),
            &mut |_| true
        )
        .is_err()
    );

    disc.tracks[0].start = 100;
    let out2 = tempfile::tempdir().unwrap();
    let err = write(
        out2.path(),
        &disc,
        &mut Silence,
        &WriteOptions::default(),
        &mut |_| true,
    )
    .unwrap_err();
    assert!(err.to_string().contains("track 1"));
}
