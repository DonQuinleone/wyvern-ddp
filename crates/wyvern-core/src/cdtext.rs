//! CD-Text in the lead-in R-W subcode, as stored in a DDP's CDTEXT.BIN: 18-byte packs
//! (4 header bytes, 12 payload bytes, CRC-16) in one block of ISO 8859-1 or MS-JIS text.

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

pub const PACK_LEN: usize = 18;
const PAYLOAD_LEN: usize = 12;
const MAX_PACKS: usize = 256;
pub const LANGUAGE_ENGLISH: u8 = 0x09;
pub const LANGUAGE_JAPANESE: u8 = 0x69;

/// Character code of the text packs, stored in the block's size information.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Charset {
    #[default]
    Latin1,
    /// Shift-JIS as used on Japanese releases: every character takes two bytes.
    MsJis,
}

impl Charset {
    pub fn code(self) -> u8 {
        match self {
            Self::Latin1 => 0x00,
            Self::MsJis => 0x80,
        }
    }

    pub fn from_code(code: u8) -> Self {
        if code == 0x80 {
            Self::MsJis
        } else {
            Self::Latin1
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Latin1 => "ISO 8859-1",
            Self::MsJis => "MS-JIS",
        }
    }

    fn double_byte(self) -> bool {
        self == Self::MsJis
    }
}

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
    pub charset: Charset,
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

/// Converts text to MS-JIS with every character two bytes wide. Printable ASCII becomes its
/// full-width form: a single-byte character would shift the rest of the block by one byte, so
/// a later two-byte character could be cut across packs and the two-byte terminator misread.
pub fn to_ms_jis(s: &str) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 2);
    let mut buf = [0u8; 4];
    for c in s.chars() {
        let wide = match c {
            ' ' => '\u{3000}',
            '!'..='~' => char::from_u32(c as u32 - 0x21 + 0xFF01).unwrap_or(c),
            c => c,
        };
        let (bytes, _, unmappable) = encoding_rs::SHIFT_JIS.encode(wide.encode_utf8(&mut buf));
        if unmappable || bytes.len() != 2 {
            return Err(Error::CdText(format!(
                "\"{c}\" in \"{s}\" cannot be written as MS-JIS CD-Text"
            )));
        }
        out.extend_from_slice(&bytes);
    }
    Ok(out)
}

/// Encodes one string in the block's character code, without its terminator.
pub fn encode_text(s: &str, charset: Charset) -> Result<Vec<u8>> {
    match charset {
        Charset::Latin1 => to_latin1(s),
        Charset::MsJis => to_ms_jis(s),
    }
}

fn decode_text(b: &[u8], charset: Charset) -> String {
    match charset {
        Charset::Latin1 => from_latin1(b),
        Charset::MsJis => encoding_rs::SHIFT_JIS
            .decode_without_bom_handling(b)
            .0
            .into_owned(),
    }
}

/// Splits a pack type's byte stream at its terminators: one zero byte, or two for double-byte
/// text, where a Shift-JIS lead byte always takes the following byte with it.
fn split_strings(bytes: &[u8], charset: Charset) -> Vec<&[u8]> {
    if !charset.double_byte() {
        return bytes.split(|&b| b == 0).collect();
    }
    let mut out = Vec::new();
    let (mut start, mut i) = (0, 0);
    while i < bytes.len() {
        match bytes[i] {
            0 => {
                out.push(&bytes[start..i]);
                i += if bytes.get(i + 1) == Some(&0) { 2 } else { 1 };
                start = i;
            }
            0x81..=0x9F | 0xE0..=0xFC => i += 2,
            _ => i += 1,
        }
    }
    out.push(&bytes[start.min(bytes.len())..]);
    out
}

/// Every text field that the block's character code cannot hold, as (track index or `None`
/// for the album, field name, reason).
pub fn unencodable(text: &CdText) -> Vec<(Option<usize>, &'static str, String)> {
    let mut out = Vec::new();
    let all = std::iter::once((None, &text.album))
        .chain(text.tracks.iter().enumerate().map(|(i, t)| (Some(i), t)));
    for (track, fields) in all {
        for (k, name) in TEXT_FIELDS.iter().enumerate() {
            if let Err(e) = encode_text(fields.get(k), text.charset) {
                out.push((track, *name, e.to_string()));
            }
        }
    }
    if let Some(g) = &text.genre
        && let Err(e) = to_latin1(&g.text)
    {
        out.push((None, "genre", e.to_string()));
    }
    out
}

struct PackWriter {
    packs: Vec<[u8; PACK_LEN]>,
    counts: [u8; 16],
}

impl PackWriter {
    /// Emits a byte stream where each byte is tagged with (track, position within its string).
    /// Double-byte streams have only whole two-byte characters at even offsets, so a pack
    /// boundary never falls inside one.
    fn emit(&mut self, pack_type: u8, stream: &[(u8, u8, usize)], double: bool) -> Result<()> {
        for chunk in stream.chunks(PAYLOAD_LEN) {
            let (_, track, pos) = chunk[0];
            let mut p = [0u8; PACK_LEN];
            p[0] = pack_type;
            p[1] = track;
            p[2] = self.packs.len() as u8;
            // The character position counts characters, two bytes each in double-byte text.
            p[3] = if double {
                0x80 | (pos / 2).min(15) as u8
            } else {
                pos.min(15) as u8
            };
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
            let mut bytes = encode_text(fields.get(field), text.charset)?;
            bytes.push(0);
            if text.charset.double_byte() {
                bytes.push(0);
            }
            stream.extend(
                bytes
                    .into_iter()
                    .enumerate()
                    .map(|(pos, b)| (b, track, pos)),
            );
        }
        w.emit(PT_TITLE + field as u8, &stream, text.charset.double_byte())?;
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
        w.emit(PT_GENRE, &stream, false)?;
    }

    // Three size-information packs describe the block.
    let total = w.packs.len() + 3;
    if total > MAX_PACKS {
        return Err(Error::CdText(
            "too much text: one CD-Text block holds at most 256 packs (about 3 KB)".into(),
        ));
    }
    let mut info = [0u8; 36];
    info[0] = text.charset.code();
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
    let code = Charset::from_code(charset);
    let first_track = size_info[1].max(1);
    let last_track = size_info[2].max(first_track);
    let mut text = CdText {
        album: TextFields::default(),
        tracks: vec![TextFields::default(); (last_track - first_track + 1) as usize],
        genre: None,
        first_track,
        language: size_info[28],
        charset: code,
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
        let mut parts = split_strings(&bytes, code).into_iter().peekable();
        while let Some(part) = parts.next() {
            if parts.peek().is_none() || slot >= nslots {
                break; // text after the last terminator is padding
            }
            let mut s = decode_text(part, code);
            if s == "\t" || s == "\t\t" {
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
            charset: Charset::Latin1,
        };
        t.tracks[0].title = "One".into();
        t.tracks[2].title = "Three".into();
        t.tracks[1].message = "Recorded live".into();
        let bin = encode(&t).unwrap();
        let d = decode(&bin).unwrap();
        assert!(d.bad_crc.is_empty());
        assert_eq!(d.text, t);
    }

    fn japanese() -> CdText {
        let mut t = CdText {
            album: TextFields {
                title: "東京の夜明けと長い長い帰り道".into(),
                performer: "山田花子".into(),
                ..Default::default()
            },
            tracks: vec![TextFields::default(); 3],
            genre: None,
            first_track: 1,
            language: LANGUAGE_JAPANESE,
            charset: Charset::MsJis,
        };
        t.tracks[0].title = "さくら".into();
        t.tracks[1].title = "夏祭り、ふたたび".into();
        t.tracks[2].title = "雪".into();
        t.tracks[2].performer = "山田花子".into();
        t
    }

    #[test]
    fn ms_jis_round_trip() {
        let t = japanese();
        let bin = encode(&t).unwrap();
        let d = decode(&bin).unwrap();
        assert!(d.bad_crc.is_empty());
        assert_eq!(d.charset, 0x80);
        assert_eq!(d.text, t);
    }

    #[test]
    fn ms_jis_packs_are_double_byte() {
        let bin = encode(&japanese()).unwrap();
        let packs: Vec<&[u8]> = bin.chunks(PACK_LEN).collect();
        let sizes: Vec<&&[u8]> = packs.iter().filter(|p| p[0] == PT_SIZE).collect();
        assert_eq!(sizes[0][4], 0x80, "character code in the size information");
        assert_eq!(sizes[2][4 + 4], LANGUAGE_JAPANESE);
        let mut titles = Vec::new();
        for p in &packs {
            if p[0] <= 0x85 {
                assert_eq!(p[3] & 0x80, 0x80, "DBCC flag on text packs");
                // Each payload decodes on its own: no character is cut across packs.
                let (_, _, bad) = encoding_rs::SHIFT_JIS.decode(&p[4..16]);
                assert!(!bad, "pack {:02X?} splits a character", &p[4..16]);
            } else {
                assert_eq!(p[3] & 0x80, 0);
            }
            if p[0] == PT_TITLE {
                titles.push(*p);
            }
        }
        // The 14-character album title fills two packs (6 characters each) and part of a third.
        assert_eq!(titles[1][3] & 0x0F, 6);
        assert_eq!(titles[2][3] & 0x0F, 12);
        // Strings end in two zero bytes: the album title's 28 bytes are followed by 00 00.
        let stream: Vec<u8> = titles.iter().flat_map(|p| p[4..16].to_vec()).collect();
        assert_eq!(&stream[28..30], &[0, 0]);
        assert_eq!(
            &stream[30..32],
            &[0x82, 0xB3],
            "track 1 title starts with さ"
        );
    }

    #[test]
    fn ms_jis_widens_ascii_and_rejects_what_it_cannot_hold() {
        assert_eq!(to_ms_jis("AB 1").unwrap(), to_ms_jis("ＡＢ　１").unwrap());
        assert_eq!(to_ms_jis("~").unwrap().len(), 2);
        assert!(
            to_ms_jis("ｶﾀｶﾅ").is_err(),
            "half-width katakana is single-byte"
        );
        assert!(to_ms_jis("Café").is_err());
        let mut t = japanese();
        t.tracks[1].composer = "Ünal".into();
        t.album.title = "Ｃａｆé".into();
        let bad = unencodable(&t);
        assert_eq!(
            bad.iter().map(|b| (b.0, b.1)).collect::<Vec<_>>(),
            vec![(None, "title"), (Some(1), "composer")]
        );
        t.charset = Charset::Latin1;
        assert_eq!(unencodable(&t).len(), 6);
    }
}
