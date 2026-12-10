//! DDP 2.00 filesets for Red Book audio CDs.
//!
//! A fileset holds DDPID (identifier), DDPMS (map of the streams), a PQ descriptor
//! (subcode positions, flags, ISRC, UPC/EAN), IMAGE.DAT (16-bit little-endian stereo PCM in
//! 2352-byte sectors from 00:00:00) and optionally CDTEXT.BIN. All descriptor fields are
//! fixed-width ASCII.

mod read;
mod verify;
mod write;

pub use read::{DdpImage, read};
pub use verify::{Finding, Level, Report, verify};
pub use write::{SampleSource, WriteOptions, Written, write};

pub const DDPID_FILE: &str = "DDPID";
pub const DDPMS_FILE: &str = "DDPMS";
pub const PQ_FILE: &str = "PQDESCR";
pub const IMAGE_FILE: &str = "IMAGE.DAT";
pub const CDTEXT_FILE: &str = "CDTEXT.BIN";
pub const DEFAULT_CHECKSUM_FILE: &str = "CHECKSUM.MD5";

const ID_LEN: usize = 128;
const MS_LEN: usize = 128;
const PQ_LEN: usize = 64;

/// Field layout as (name, length); offsets follow from the order.
const ID_FIELDS: [(&str, usize); 14] = [
    ("DDPID", 8),
    ("UPC", 13),
    ("MSS", 8),
    ("MSL", 8),
    ("MED", 1),
    ("MID", 48),
    ("BK", 1),
    ("TYPE", 2),
    ("NSIDE", 1),
    ("SIDE", 1),
    ("NLAYER", 1),
    ("LAYER", 1),
    ("SIZ", 2),
    ("TXT", 33),
];

const MS_FIELDS: [(&str, usize); 23] = [
    ("MPV", 4),
    ("DST", 2),
    ("DSP", 8),
    ("DSL", 8),
    ("DSS", 8),
    ("SUB", 8),
    ("CDM", 2),
    ("SSM", 1),
    ("SCR", 1),
    ("PRE1", 4),
    ("PRE2", 4),
    ("PST", 4),
    ("MED", 1),
    ("TRK", 2),
    ("IDX", 2),
    ("ISRC", 12),
    ("SIZ", 3),
    ("DSI", 17),
    ("NEW", 1),
    ("PRE1NXT", 4),
    ("PAUSEADD", 8),
    ("OFS", 9),
    ("PAD", 15),
];

const PQ_FIELDS: [(&str, usize); 12] = [
    ("SPV", 4),
    ("TRK", 2),
    ("IDX", 2),
    ("HRS", 2),
    ("MIN", 2),
    ("SEC", 2),
    ("FRM", 2),
    ("CTRL1", 2),
    ("CTRL2", 2),
    ("ISRC", 12),
    ("UPC", 13),
    ("TXT", 19),
];

/// A fixed-width ASCII record, read or written by field name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    layout: &'static [(&'static str, usize)],
    bytes: Vec<u8>,
}

impl Record {
    fn blank(layout: &'static [(&'static str, usize)]) -> Self {
        let len = layout.iter().map(|f| f.1).sum();
        Self {
            layout,
            bytes: vec![b' '; len],
        }
    }

    fn from_bytes(layout: &'static [(&'static str, usize)], bytes: &[u8]) -> Self {
        Self {
            layout,
            bytes: bytes.to_vec(),
        }
    }

    fn span(&self, name: &str) -> (usize, usize) {
        let mut offset = 0;
        for (n, len) in self.layout {
            if *n == name {
                return (offset, *len);
            }
            offset += len;
        }
        unreachable!("unknown DDP field {name}")
    }

    /// Raw field text, untrimmed.
    pub fn raw(&self, name: &str) -> String {
        let (o, l) = self.span(name);
        self.bytes[o..o + l].iter().map(|&b| b as char).collect()
    }

    /// Field text with surrounding spaces removed.
    pub fn get(&self, name: &str) -> String {
        self.raw(name).trim().to_string()
    }

    /// Field as a decimal number; `None` when blank or not a number.
    pub fn num(&self, name: &str) -> Option<u32> {
        let v = self.get(name);
        if v.is_empty() { None } else { v.parse().ok() }
    }

    /// Sets a field, left-aligned and padded with spaces.
    fn set(&mut self, name: &str, value: &str) {
        let (o, l) = self.span(name);
        debug_assert!(value.len() <= l, "{name} value too long");
        let field = &mut self.bytes[o..o + l];
        field.fill(b' ');
        for (d, s) in field.iter_mut().zip(value.bytes()) {
            *d = if s.is_ascii() && !s.is_ascii_control() {
                s
            } else {
                b'?'
            };
        }
    }

    /// Sets a number zero-padded to the field width.
    fn set_num(&mut self, name: &str, value: u64) {
        let (_, l) = self.span(name);
        self.set(name, &format!("{value:0l$}"));
    }

    /// Sets a number right-aligned and padded with spaces.
    fn set_num_right(&mut self, name: &str, value: u64) {
        let (_, l) = self.span(name);
        self.set(name, &format!("{value:>l$}"));
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn fields(&self) -> Vec<(&'static str, String)> {
        self.layout.iter().map(|(n, _)| (*n, self.raw(n))).collect()
    }
}

/// One PQ descriptor entry in decoded form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PqEntry {
    /// `None` for the lead-out ("AA"); `Some(0)` for the lead-in.
    pub track: Option<u8>,
    pub index: u8,
    /// Absolute position in frames.
    pub frame: u32,
    pub control: Option<u8>,
    pub isrc: String,
    pub upc: String,
}

impl PqEntry {
    fn decode(r: &Record) -> Result<Self, String> {
        if r.raw("SPV") != "VVVS" {
            return Err(format!(
                "entry starts with \"{}\" instead of VVVS",
                r.raw("SPV")
            ));
        }
        let track = match r.get("TRK").as_str() {
            "AA" => None,
            t => Some(
                t.parse::<u8>()
                    .map_err(|_| format!("bad track number \"{t}\""))?,
            ),
        };
        let index = r
            .num("IDX")
            .ok_or_else(|| format!("bad index \"{}\"", r.raw("IDX")))? as u8;
        let part = |n: &str| r.num(n).unwrap_or(0);
        let frame = ((part("HRS") * 60 + part("MIN")) * 60 + part("SEC")) * 75 + part("FRM");
        let ctrl = r.get("CTRL1");
        let control = if ctrl.is_empty() {
            None
        } else {
            Some(u8::from_str_radix(&ctrl, 16).map_err(|_| format!("bad control \"{ctrl}\""))?)
        };
        Ok(Self {
            track,
            index,
            frame,
            control,
            isrc: r.get("ISRC"),
            upc: r.get("UPC"),
        })
    }
}

#[cfg(test)]
mod tests;
