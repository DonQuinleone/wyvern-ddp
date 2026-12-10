//! CDRWin cue sheets: export of a one-file image of the disc, and import of cue sheets that
//! reference any number of audio files.
//!
//! As on a real disc, file time 00:00:00 of the first file is disc time 00:02:00 (LBA 0), so a
//! track 1 INDEX 00 in the file is a pregap beyond the mandatory two seconds.

use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use crate::audio::{self, convert};
use crate::cdtext::{GENRES, Genre, TextFields};
use crate::error::IoContext;
use crate::export::audio::{AudioExportOptions, AudioFormat, album_genre, export_disc_from};
use crate::import::{ImportOptions, load_source, title_from_filename};
use crate::msf::{FIRST_PREGAP, Msf, SAMPLE_RATE, SAMPLES_PER_FRAME, frames_to_samples};
use crate::project::{ChannelMap, Clip, Project, Source, SourceInfo, Track, frame_ceil};
use crate::{Error, Result};

fn quote(s: &str) -> String {
    let clean: String = s
        .chars()
        .map(|c| match c {
            '"' => '\'',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    format!("\"{clean}\"")
}

fn push(out: &mut String, indent: &str, line: &str) {
    out.push_str(indent);
    out.push_str(line);
    out.push_str("\r\n");
}

fn push_text(out: &mut String, indent: &str, t: &TextFields) {
    for (key, v) in [
        ("TITLE", &t.title),
        ("PERFORMER", &t.performer),
        ("SONGWRITER", &t.songwriter),
    ] {
        if !v.is_empty() {
            push(out, indent, &format!("{key} {}", quote(v)));
        }
    }
    for (key, v) in [
        ("COMPOSER", &t.composer),
        ("ARRANGER", &t.arranger),
        ("MESSAGE", &t.message),
    ] {
        if !v.is_empty() {
            push(out, indent, &format!("REM {key} {}", quote(v)));
        }
    }
}

/// Disc frame at which the one-file image starts: 00:02:00, or track 1 index 01 if earlier.
fn image_start(project: &Project) -> u32 {
    project
        .tracks
        .first()
        .map_or(FIRST_PREGAP, |t| t.start.min(FIRST_PREGAP))
}

fn cue_text(project: &Project, file_name: &str, kind: &str) -> String {
    let disc = project.disc();
    let origin = image_start(project);
    let at = |f: u32| Msf::from_frames(f.saturating_sub(origin));
    let mut out = String::new();
    let genre = album_genre(project);
    if !genre.is_empty() {
        push(&mut out, "", &format!("REM GENRE {}", quote(&genre)));
    }
    push(&mut out, "", "REM COMMENT \"Wyvern DDP\"");
    if let Some(upc) = &disc.upc {
        push(&mut out, "", &format!("CATALOG {upc}"));
    }
    push_text(&mut out, "", &project.album.text);
    push(&mut out, "", &format!("FILE {} {kind}", quote(file_name)));
    for (i, t) in disc.tracks.iter().enumerate() {
        push(&mut out, "  ", &format!("TRACK {:02} AUDIO", i + 1));
        if t.copy_permitted || t.pre_emphasis {
            let mut flags = String::from("FLAGS");
            if t.copy_permitted {
                flags.push_str(" DCP");
            }
            if t.pre_emphasis {
                flags.push_str(" PRE");
            }
            push(&mut out, "    ", &flags);
        }
        push_text(&mut out, "    ", &project.tracks[i].text);
        if let Some(isrc) = &t.isrc {
            push(&mut out, "    ", &format!("ISRC {isrc}"));
        }
        let pregap = if i == 0 {
            (t.start > origin).then_some(origin)
        } else {
            t.pregap
        };
        if let Some(p) = pregap {
            push(&mut out, "    ", &format!("INDEX 00 {}", at(p)));
        }
        push(&mut out, "    ", &format!("INDEX 01 {}", at(t.start)));
        for (k, f) in t.indexes.iter().enumerate() {
            push(&mut out, "    ", &format!("INDEX {:02} {}", k + 2, at(*f)));
        }
    }
    out
}

/// A cue sheet describing one WAV file of the whole disc, from 00:02:00 (track 1 index 01 on a
/// standard disc) to the lead-out, as written by [`export_cue_with_audio`].
pub fn export_cue(project: &Project, wav_file_name: &str) -> String {
    cue_text(project, wav_file_name, "WAVE")
}

/// Writes the cue sheet and, beside it with the same name, the audio file it describes.
/// Returns the audio file's path.
pub fn export_cue_with_audio(
    project: &Project,
    cue_path: &Path,
    opts: &AudioExportOptions,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<PathBuf> {
    if project.tracks.is_empty() {
        return Err(Error::Project("the project has no tracks".into()));
    }
    let audio_path = cue_path.with_extension(opts.format.extension());
    let name = audio_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let kind = match opts.format {
        AudioFormat::Wav => "WAVE",
        AudioFormat::Aiff => "AIFF",
        AudioFormat::Flac => "FLAC",
        AudioFormat::Mp3 => "MP3",
        AudioFormat::Ogg => "OGG",
    };
    export_disc_from(project, image_start(project), &audio_path, opts, progress)?;
    fs::write(cue_path, cue_text(project, &name, kind)).at(cue_path)?;
    Ok(audio_path)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CueFile {
    pub name: String,
    /// Upper-case type: WAVE, AIFF, MP3, FLAC, BINARY, MOTOROLA, or empty.
    pub kind: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CueTrack {
    pub number: u32,
    pub text: TextFields,
    pub isrc: String,
    pub copy_permitted: bool,
    pub pre_emphasis: bool,
    /// PREGAP silence in frames, not taken from the file.
    pub pregap: u32,
    /// POSTGAP silence in frames.
    pub postgap: u32,
    /// (index number, file, frames from the start of that file), in sheet order.
    pub indexes: Vec<(u32, usize, u32)>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CueSheet {
    pub catalog: String,
    pub album: TextFields,
    pub genre: String,
    pub files: Vec<CueFile>,
    pub tracks: Vec<CueTrack>,
    /// Things that were ignored, for the user's information.
    pub warnings: Vec<String>,
}

/// Splits a line into words, keeping quoted strings (without their quotes) together.
fn tokens(line: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let mut chars = line.trim().chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c == '"' {
            chars.next();
            let s: String = chars.by_ref().take_while(|c| *c != '"').collect();
            out.push((s, true));
        } else {
            let mut s = String::new();
            while let Some(&c) = chars.peek() {
                if c.is_whitespace() {
                    break;
                }
                s.push(c);
                chars.next();
            }
            out.push((s, false));
        }
    }
    out
}

/// Decodes a cue sheet as UTF-8 (with or without BOM), falling back to Latin-1.
pub fn decode_text(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    String::from_utf8(bytes.to_vec()).unwrap_or_else(|_| bytes.iter().map(|&b| b as char).collect())
}

/// Parses a CDRWin cue sheet.
pub fn parse_cue(text: &str) -> Result<CueSheet> {
    let mut sheet = CueSheet::default();
    for (n, line) in text.lines().enumerate() {
        let err = |m: String| Error::Project(format!("cue sheet line {}: {m}", n + 1));
        let t = tokens(line);
        let Some((cmd, _)) = t.first() else {
            continue;
        };
        let cmd = cmd.to_ascii_uppercase();
        let rest = || {
            t[1..]
                .iter()
                .map(|(s, _)| s.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        };
        let arg = |i: usize| t.get(i).map_or("", |(s, _)| s.as_str());
        let time = |i: usize| {
            Msf::parse(arg(i))
                .map(Msf::to_frames)
                .ok_or_else(|| err(format!("\"{}\" is not a time (mm:ss:ff)", arg(i))))
        };
        let in_track = !sheet.tracks.is_empty();
        let text = match sheet.tracks.last_mut() {
            Some(track) => &mut track.text,
            None => &mut sheet.album,
        };
        match cmd.as_str() {
            "TITLE" => text.title = rest(),
            "PERFORMER" => text.performer = rest(),
            "SONGWRITER" => text.songwriter = rest(),
            "REM" => {
                let value = t[2.min(t.len())..]
                    .iter()
                    .map(|(s, _)| s.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
                match arg(1).to_ascii_uppercase().as_str() {
                    "COMPOSER" => text.composer = value,
                    "ARRANGER" => text.arranger = value,
                    "MESSAGE" => text.message = value,
                    "GENRE" if !in_track => sheet.genre = value,
                    _ => {}
                }
            }
            "CATALOG" => sheet.catalog = rest(),
            "CDTEXTFILE" => sheet.warnings.push(format!(
                "CDTEXTFILE {} is ignored; CD-Text is taken from the cue sheet",
                rest()
            )),
            "FILE" => {
                if t.len() < 2 {
                    return Err(err("FILE needs a file name".into()));
                }
                let (name, kind) = if t[1].1 || t.len() <= 3 {
                    (
                        t[1].0.clone(),
                        t.get(2).map_or(String::new(), |k| k.0.clone()),
                    )
                } else {
                    let names: Vec<&str> =
                        t[1..t.len() - 1].iter().map(|(s, _)| s.as_str()).collect();
                    (names.join(" "), t[t.len() - 1].0.clone())
                };
                sheet.files.push(CueFile {
                    name,
                    kind: kind.to_ascii_uppercase(),
                });
            }
            "TRACK" => {
                if sheet.files.is_empty() {
                    return Err(err("TRACK before any FILE".into()));
                }
                let kind = arg(2).to_ascii_uppercase();
                if kind != "AUDIO" {
                    return Err(err(format!(
                        "track {} is a {kind} track; only audio tracks can be imported",
                        arg(1)
                    )));
                }
                sheet.tracks.push(CueTrack {
                    number: arg(1).parse().unwrap_or(sheet.tracks.len() as u32 + 1),
                    ..Default::default()
                });
            }
            "INDEX" | "PREGAP" | "POSTGAP" | "ISRC" | "FLAGS" => {
                let file = sheet.files.len().saturating_sub(1);
                let Some(track) = sheet.tracks.last_mut() else {
                    return Err(err(format!("{cmd} before any TRACK")));
                };
                match cmd.as_str() {
                    "INDEX" => {
                        let number = arg(1)
                            .parse()
                            .map_err(|_| err(format!("\"{}\" is not an index number", arg(1))))?;
                        track.indexes.push((number, file, time(2)?));
                    }
                    "PREGAP" => track.pregap = time(1)?,
                    "POSTGAP" => track.postgap = time(1)?,
                    "ISRC" => track.isrc = arg(1).to_string(),
                    _ => {
                        for (flag, _) in &t[1..] {
                            match flag.to_ascii_uppercase().as_str() {
                                "DCP" => track.copy_permitted = true,
                                "PRE" => track.pre_emphasis = true,
                                _ => {}
                            }
                        }
                    }
                }
            }
            other => sheet.warnings.push(format!(
                "line {}: {other} is not supported and was ignored",
                n + 1
            )),
        }
    }
    Ok(sheet)
}

/// Finds a file named in a cue sheet, also accepting the same name with another audio
/// extension (cue sheets often outlive a conversion to FLAC).
fn resolve(base: &Path, name: &str, warnings: &mut Vec<String>) -> Result<PathBuf> {
    let path = base.join(name.replace('\\', "/"));
    if path.is_file() {
        return Ok(path);
    }
    for ext in audio::EXTENSIONS {
        let alt = path.with_extension(ext);
        if alt.is_file() {
            warnings.push(format!(
                "{name} was not found; {} was used instead",
                alt.display()
            ));
            return Ok(alt);
        }
    }
    Err(Error::Project(format!(
        "{name}, named in the cue sheet, was not found in {}",
        base.display()
    )))
}

/// Raw 16-bit stereo audio: little-endian is read in place, big-endian is copied into a
/// byte-swapped WAV in the cache.
fn raw_source(p: &mut Project, path: &Path, big_endian: bool, cache_dir: &Path) -> Result<u64> {
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let frames = fs::metadata(&path).at(&path)?.len() / 4;
    if frames == 0 {
        return Err(Error::Audio {
            path,
            reason: "the file holds no audio".into(),
        });
    }
    let converted = if big_endian {
        let dest = convert::cache_path(cache_dir, &[&path], SAMPLE_RATE)?;
        if !dest.is_file() {
            fs::create_dir_all(cache_dir).at(cache_dir)?;
            swap_to_wav(&path, &dest, frames)?;
        }
        Some(dest)
    } else {
        None
    };
    let id = p.new_id();
    p.sources.push(Source {
        id,
        path,
        info: SourceInfo {
            format: if big_endian {
                "BIN (big-endian)"
            } else {
                "BIN"
            }
            .into(),
            sample_rate: SAMPLE_RATE,
            channels: 2,
            bits: 16,
            float: false,
            frames,
        },
        converted,
        length: frames,
        channel_map: ChannelMap::Both,
        raw_offset: (!big_endian).then_some(0),
        right: None,
    });
    Ok(id)
}

fn swap_to_wav(from: &Path, dest: &Path, frames: u64) -> Result<()> {
    let tmp = dest.with_extension("partial");
    let data_len = frames * 4;
    let result = (|| {
        let mut out = BufWriter::new(File::create(&tmp).at(&tmp)?);
        let mut h = Vec::with_capacity(44);
        h.extend_from_slice(b"RIFF");
        h.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
        h.extend_from_slice(b"WAVEfmt ");
        for v in [
            16u32,
            0x0002_0001,
            SAMPLE_RATE,
            SAMPLE_RATE * 4,
            0x0010_0004,
        ] {
            h.extend_from_slice(&v.to_le_bytes());
        }
        h.extend_from_slice(b"data");
        h.extend_from_slice(&(data_len as u32).to_le_bytes());
        out.write_all(&h).at(&tmp)?;
        let mut src = BufReader::new(File::open(from).at(from)?).take(data_len);
        let mut buf = vec![0u8; 1 << 16];
        loop {
            let n = src.read(&mut buf).at(from)?;
            if n == 0 {
                break;
            }
            for pair in buf[..n].as_chunks_mut::<2>().0 {
                pair.swap(0, 1);
            }
            out.write_all(&buf[..n]).at(&tmp)?;
        }
        out.flush().at(&tmp)
    })();
    match result {
        Ok(()) => fs::rename(&tmp, dest).at(dest),
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            Err(e)
        }
    }
}

/// Silence inserted into the timeline by PREGAP or POSTGAP, before `offset` samples of `file`.
struct Insert {
    file: usize,
    offset: u64,
    len: u64,
}

/// Opens a cue sheet as a new project, with the audio files placed one after another.
pub fn import_cue(
    path: &Path,
    opts: &ImportOptions,
    cache_dir: &Path,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<Project> {
    let bytes = fs::read(path).at(path)?;
    let mut sheet = parse_cue(&decode_text(&bytes))?;
    if sheet.tracks.is_empty() {
        return Err(Error::Project(format!("{} has no tracks", path.display())));
    }
    let base = path.parent().unwrap_or(Path::new("."));
    let mut p = Project::default();

    let count = sheet.files.len();
    let mut paths = Vec::new();
    let mut lengths = Vec::new();
    for (k, f) in sheet.files.iter().enumerate() {
        let file = resolve(base, &f.name, &mut sheet.warnings)?;
        let id = match f.kind.as_str() {
            "BINARY" => raw_source(&mut p, &file, false, cache_dir)?,
            "MOTOROLA" => raw_source(&mut p, &file, true, cache_dir)?,
            _ => load_source(&mut p, &file, opts.mono, cache_dir, &mut |x| {
                progress((k as f32 + x) / count as f32)
            })?,
        };
        lengths.push(p.source(id).map_or(0, |s| s.length));
        paths.push((id, file));
        if !progress((k + 1) as f32 / count as f32) {
            return Err(Error::Cancelled);
        }
    }

    let tracks = &sheet.tracks;
    let first_index = |t: &CueTrack| -> Result<(usize, u64)> {
        t.indexes
            .first()
            .map(|&(_, f, o)| (f, frames_to_samples(o)))
            .ok_or_else(|| Error::Project(format!("track {} has no INDEX", t.number)))
    };
    let pregap_of = |i: usize, t: &CueTrack| {
        if i == 0 {
            t.pregap.saturating_sub(FIRST_PREGAP)
        } else {
            t.pregap
        }
    };
    let mut inserts = Vec::new();
    for (i, t) in tracks.iter().enumerate() {
        let (file, offset) = first_index(t)?;
        if i > 0 && tracks[i - 1].postgap > 0 {
            inserts.push(Insert {
                file,
                offset,
                len: frames_to_samples(tracks[i - 1].postgap),
            });
        }
        let pregap = pregap_of(i, t);
        if pregap > 0 {
            inserts.push(Insert {
                file,
                offset,
                len: frames_to_samples(pregap),
            });
        }
    }
    let last = tracks.last().unwrap();
    if last.postgap > 0 {
        inserts.push(Insert {
            file: count - 1,
            offset: lengths[count - 1],
            len: frames_to_samples(last.postgap),
        });
    }
    let file_start: Vec<u64> = lengths
        .iter()
        .scan(0, |acc, l| {
            let s = *acc;
            *acc += l;
            Some(s)
        })
        .collect();
    let origin = frames_to_samples(FIRST_PREGAP);
    let position = |file: usize, offset: u64| -> u64 {
        origin
            + file_start[file]
            + offset
            + inserts
                .iter()
                .filter(|i| (i.file, i.offset) <= (file, offset))
                .map(|i| i.len)
                .sum::<u64>()
    };
    let to_frame = |s: u64| ((s + SAMPLES_PER_FRAME / 2) / SAMPLES_PER_FRAME) as u32;

    let lane = p.lanes[0].id;
    for (k, (source, file)) in paths.iter().enumerate() {
        let mut cuts: Vec<u64> = inserts
            .iter()
            .filter(|i| i.file == k && i.offset > 0 && i.offset < lengths[k])
            .map(|i| i.offset)
            .collect();
        cuts.insert(0, 0);
        cuts.push(lengths[k]);
        cuts.dedup();
        let name = file
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        for w in cuts.windows(2) {
            let id = p.new_id();
            p.clips.push(Clip {
                id,
                source: *source,
                lane,
                name: name.clone(),
                position: position(k, w[0]),
                offset: w[0],
                length: w[1] - w[0],
                gain_db: 0.0,
                fade_in: Default::default(),
                fade_out: Default::default(),
                muted: false,
            });
        }
    }

    for (i, t) in tracks.iter().enumerate() {
        let at = |&(_, f, o): &(u32, usize, u32)| position(f, frames_to_samples(o));
        let one = t
            .indexes
            .iter()
            .find(|x| x.0 == 1)
            .ok_or_else(|| Error::Project(format!("track {} has no INDEX 01", t.number)))?;
        let start = to_frame(at(one));
        let pregap = if i == 0 {
            None
        } else if t.pregap > 0 {
            let (f, o) = first_index(t)?;
            Some(to_frame(position(f, o) - frames_to_samples(t.pregap)))
        } else {
            t.indexes.iter().find(|x| x.0 == 0).map(|x| to_frame(at(x)))
        };
        let mut text = t.text.clone();
        let files_with_track_start = tracks
            .iter()
            .filter(|o| o.indexes.iter().any(|x| x.0 == 1 && x.1 == one.1))
            .count();
        if text.title.is_empty() && opts.titles_from_filenames && files_with_track_start == 1 {
            text.title = title_from_filename(&paths[one.1].1, opts);
        }
        let id = p.new_id();
        p.tracks.push(Track {
            id,
            pregap: pregap.filter(|g| *g < start),
            start,
            indexes: t
                .indexes
                .iter()
                .filter(|x| x.0 >= 2)
                .map(|x| to_frame(at(x)))
                .collect(),
            text,
            isrc: t.isrc.clone(),
            copy_permitted: t.copy_permitted,
            pre_emphasis: t.pre_emphasis,
            ..Default::default()
        });
    }
    let total = lengths.iter().sum::<u64>() + inserts.iter().map(|i| i.len).sum::<u64>();
    p.end = frame_ceil(origin + total);
    p.sort_tracks();

    p.album.text = sheet.album.clone();
    p.album.upc = sheet.catalog.clone();
    if !sheet.genre.is_empty() {
        p.album.genre = Some(
            match GENRES
                .iter()
                .skip(2)
                .position(|g| g.eq_ignore_ascii_case(&sheet.genre))
            {
                Some(i) => Genre {
                    code: i as u16 + 2,
                    text: String::new(),
                },
                None => Genre {
                    code: 1,
                    text: sheet.genre.clone(),
                },
            },
        );
    }
    Ok(p)
}
