//! CD-Text in the lead-in R-W subcode, as stored in a DDP's CDTEXT.BIN: 18-byte packs
//! (4 header bytes, 12 payload bytes, CRC-16) in one block of ISO 8859-1 text.

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

pub const PACK_LEN: usize = 18;
const PAYLOAD_LEN: usize = 12;
const MAX_PACKS: usize = 256;
pub const LANGUAGE_ENGLISH: u8 = 0x09;

/// Text pack types 0x80 to 0x85, in order.
pub const TEXT_FIELDS: [&str; 6] = [
    "title",
    "performer",
    "songwriter",
    "composer",
    "arranger",
    "message",
];
const PT_TITLE: u8 = 0x80;
const PT_GENRE: u8 = 0x87;
const PT_SIZE: u8 = 0x8F;

pub const GENRES: [&str; 28] = [
    "Not used",
    "Not defined",
    "Adult contemporary",
    "Alternative rock",
    "Children's music",
    "Classical",
    "Contemporary Christian",
    "Country",
    "Dance",
    "Easy listening",
    "Erotic",
    "Folk",
    "Gospel",
    "Hip hop",
    "Jazz",
    "Latin",
    "Musical",
    "New age",
    "Opera",
    "Operetta",
    "Pop",
    "Rap",
    "Reggae",
    "Rock",
    "Rhythm and blues",
    "Sound effects",
    "Spoken word",
    "World music",
];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextFields {
    pub title: String,
    pub performer: String,
    pub songwriter: String,
    pub composer: String,
    pub arranger: String,
    pub message: String,
}

impl TextFields {
    pub fn get(&self, i: usize) -> &str {
        match i {
            0 => &self.title,
            1 => &self.performer,
            2 => &self.songwriter,
            3 => &self.composer,
            4 => &self.arranger,
            _ => &self.message,
        }
    }

    pub fn get_mut(&mut self, i: usize) -> &mut String {
        match i {
            0 => &mut self.title,
            1 => &mut self.performer,
            2 => &mut self.songwriter,
            3 => &mut self.composer,
            4 => &mut self.arranger,
            _ => &mut self.message,
        }
    }

    pub fn is_empty(&self) -> bool {
        (0..6).all(|i| self.get(i).is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Genre {
    /// Index into [`GENRES`]; 0 means none.
    pub code: u16,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CdText {
    pub album: TextFields,
    /// One entry per track, starting at `first_track`.
    pub tracks: Vec<TextFields>,
    pub genre: Option<Genre>,
    pub first_track: u8,
    pub language: u8,
}

impl CdText {
    pub fn is_empty(&self) -> bool {
        self.album.is_empty()
            && self.tracks.iter().all(TextFields::is_empty)
            && self
                .genre
                .as_ref()
                .is_none_or(|g| g.code == 0 && g.text.is_empty())
    }
}

/// CRC-16/CCITT (polynomial 0x1021, initial value 0), inverted, as used by CD-Text packs.
pub fn crc16(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &byte in data {
        crc ^= (byte as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
    }
    !crc
}

/// Converts text to ISO 8859-1, rejecting characters it cannot represent.
pub fn to_latin1(s: &str) -> Result<Vec<u8>> {
    s.chars()
        .map(|c| match c as u32 {
            0x20..=0x7E | 0xA0..=0xFF => Ok(c as u8),
            _ => Err(Error::CdText(format!(
                "\"{c}\" in \"{s}\" cannot be written as ISO 8859-1 CD-Text"
            ))),
        })
        .collect()
}

fn from_latin1(b: &[u8]) -> String {
    b.iter().map(|&c| c as char).collect()
}

struct PackWriter {
    packs: Vec<[u8; PACK_LEN]>,
    counts: [u8; 16],
}

impl PackWriter {
    /// Emits a byte stream where each byte is tagged with (track, position within its string).
    fn emit(&mut self, pack_type: u8, stream: &[(u8, u8, usize)]) -> Result<()> {
        for chunk in stream.chunks(PAYLOAD_LEN) {
            let (_, track, pos) = chunk[0];
            let mut p = [0u8; PACK_LEN];
            p[0] = pack_type;
            p[1] = track;
            p[2] = self.packs.len() as u8;
            p[3] = pos.min(15) as u8;
            for (i, (b, _, _)) in chunk.iter().enumerate() {
                p[4 + i] = *b;
            }
            self.push(p)?;
            self.counts[(pack_type - PT_TITLE) as usize] += 1;
        }
        Ok(())
    }

    fn push(&mut self, mut p: [u8; PACK_LEN]) -> Result<()> {
        if self.packs.len() >= MAX_PACKS {
            return Err(Error::CdText(
                "too much text: one CD-Text block holds at most 256 packs (about 3 KB)".into(),
            ));
        }
        p[2] = self.packs.len() as u8;
        let crc = crc16(&p[..16]);
        p[16..].copy_from_slice(&crc.to_be_bytes());
        self.packs.push(p);
        Ok(())
    }
}

/// Encodes CD-Text block 0. Returns an empty vector when there is no text at all.
pub fn encode(text: &CdText) -> Result<Vec<u8>> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let ntracks = text.tracks.len();
    if ntracks == 0 {
        return Err(Error::CdText("CD-Text needs at least one track".into()));
    }
    let last_track = text.first_track as usize + ntracks - 1;
    if last_track > 99 {
        return Err(Error::CdText("track numbers above 99".into()));
    }
    let mut w = PackWriter {
        packs: Vec::new(),
        counts: [0; 16],
    };

    for field in 0..TEXT_FIELDS.len() {
        let used = !text.album.get(field).is_empty()
            || text.tracks.iter().any(|t| !t.get(field).is_empty());
        // The title pack type is mandatory whenever CD-Text is present.
        if !used && field != 0 {
            continue;
        }
        let mut stream = Vec::new();
        let strings = std::iter::once(&text.album).chain(text.tracks.iter());
        for (i, fields) in strings.enumerate() {
            let track = if i == 0 {
                0
            } else {
                text.first_track + (i as u8 - 1)
            };
            let mut bytes = to_latin1(fields.get(field))?;
            bytes.push(0);
            stream.extend(
                bytes
                    .into_iter()
                    .enumerate()
                    .map(|(pos, b)| (b, track, pos)),
            );
        }
        w.emit(PT_TITLE + field as u8, &stream)?;
    }

    if let Some(genre) = text
        .genre
        .as_ref()
        .filter(|g| g.code != 0 || !g.text.is_empty())
    {
        let mut bytes = genre.code.to_be_bytes().to_vec();
        bytes.extend(to_latin1(&genre.text)?);
        bytes.push(0);
        let stream: Vec<_> = bytes
            .into_iter()
            .enumerate()
            .map(|(pos, b)| (b, 0, pos))
            .collect();
        w.emit(PT_GENRE, &stream)?;
    }

    // Three size-information packs describe the block.
    let total = w.packs.len() + 3;
    if total > MAX_PACKS {
        return Err(Error::CdText(
            "too much text: one CD-Text block holds at most 256 packs (about 3 KB)".into(),
        ));
    }
    let mut info = [0u8; 36];
    info[0] = 0x00; // ISO 8859-1
    info[1] = text.first_track;
    info[2] = last_track as u8;
    info[3] = 0x00; // no copy protection flags
    w.counts[15] = 3;
    info[4..20].copy_from_slice(&w.counts);
    info[20] = (total - 1) as u8;
    info[28] = text.language;
    for (i, chunk) in info.chunks(PAYLOAD_LEN).enumerate() {
        let mut p = [0u8; PACK_LEN];
        p[0] = PT_SIZE;
        p[1] = i as u8;
        p[4..16].copy_from_slice(chunk);
        w.push(p)?;
    }
    Ok(w.packs.concat())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decoded {
    pub text: CdText,
    pub charset: u8,
    pub last_track: u8,
    /// Indices of packs whose CRC did not match.
    pub bad_crc: Vec<usize>,
}

/// Decodes block 0 of a CDTEXT.BIN. Packs from other blocks are ignored.
pub fn decode(data: &[u8]) -> Result<Decoded> {
    // Some tools prefix the packs with a 4-byte length header.
    let body = if data.len() % PACK_LEN == 4 {
        &data[4..]
    } else {
        data
    };
    if body.is_empty() || body.len() % PACK_LEN != 0 {
        return Err(Error::CdText(format!(
            "length {} is not a whole number of 18-byte packs",
            data.len()
        )));
    }
    let packs: Vec<&[u8]> = body.chunks(PACK_LEN).collect();
    let mut bad_crc = Vec::new();
    let mut streams: Vec<(u8, u8, Vec<u8>)> = Vec::new();
    let mut size_info = Vec::new();
    for (i, p) in packs.iter().enumerate() {
        if crc16(&p[..16]) != u16::from_be_bytes([p[16], p[17]]) {
            bad_crc.push(i);
        }
        if (p[3] >> 4) & 0x07 != 0 {
            continue;
        }
        match p[0] {
            PT_SIZE => size_info.extend_from_slice(&p[4..16]),
            t @ 0x80..=0x8E => match streams.iter_mut().find(|s| s.0 == t) {
                Some(s) => s.2.extend_from_slice(&p[4..16]),
                None => streams.push((t, p[1], p[4..16].to_vec())),
            },
            _ => {}
        }
    }
    if size_info.len() < 36 {
        return Err(Error::CdText(
            "missing size information packs (0x8F)".into(),
        ));
    }
    let charset = size_info[0];
    let first_track = size_info[1].max(1);
    let last_track = size_info[2].max(first_track);
    let mut text = CdText {
        album: TextFields::default(),
        tracks: vec![TextFields::default(); (last_track - first_track + 1) as usize],
        genre: None,
        first_track,
        language: size_info[28],
    };
    for (pack_type, start_track, bytes) in streams {
        if pack_type == PT_GENRE {
            if bytes.len() >= 2 {
                let code = u16::from_be_bytes([bytes[0], bytes[1]]);
                let rest = &bytes[2..];
                let end = rest.iter().position(|&b| b == 0).unwrap_or(rest.len());
                text.genre = Some(Genre {
                    code,
                    text: from_latin1(&rest[..end]),
                });
            }
            continue;
        }
        let field = (pack_type - PT_TITLE) as usize;
        if field >= TEXT_FIELDS.len() {
            continue;
        }
        // Slot 0 is the album, slot k is track first_track + k - 1.
        let nslots = text.tracks.len() + 1;
        let mut slot = if start_track == 0 {
            0
        } else {
            (start_track as usize).saturating_sub(first_track as usize) + 1
        };
        let mut previous = String::new();
        let mut parts = bytes.split(|&b| b == 0).peekable();
        while let Some(part) = parts.next() {
            if parts.peek().is_none() || slot >= nslots {
                break; // text after the last terminator is padding
            }
            let mut s = from_latin1(part);
            if s == "\t" {
                s = previous.clone();
            }
            if slot == 0 {
                *text.album.get_mut(field) = s.clone();
            } else {
                *text.tracks[slot - 1].get_mut(field) = s.clone();
            }
            previous = s;
            slot += 1;
        }
    }
    Ok(Decoded {
        text,
        charset,
        last_track,
        bad_crc,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_matches_known_pack() {
        // First pack of a reference CDTEXT.BIN: title "Wyvern Test ", CRC 0x6463.
        let mut p = vec![0x80, 0x00, 0x00, 0x00];
        p.extend_from_slice(b"Wyvern Test ");
        assert_eq!(crc16(&p), 0x6463);
    }

    #[test]
    fn rejects_non_latin1() {
        assert!(to_latin1("Café").is_ok());
        assert!(to_latin1("東京").is_err());
    }

    #[test]
    fn round_trip() {
        let mut t = CdText {
            album: TextFields {
                title: "An Album With A Long Title".into(),
                performer: "Someone".into(),
                ..Default::default()
            },
            tracks: vec![TextFields::default(); 3],
            genre: Some(Genre {
                code: 15,
                text: "Late night".into(),
            }),
            first_track: 1,
            language: LANGUAGE_ENGLISH,
        };
        t.tracks[0].title = "One".into();
        t.tracks[2].title = "Three".into();
        t.tracks[1].message = "Recorded live".into();
        let bin = encode(&t).unwrap();
        let d = decode(&bin).unwrap();
        assert!(d.bad_crc.is_empty());
        assert_eq!(d.text, t);
    }
}
