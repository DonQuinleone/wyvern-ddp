//! The disc as it goes into a DDP image: absolute frame positions of every track and index,
//! subcode flags, codes and CD-Text. Frame 0 is the start of the program area (00:00:00),
//! so track 1 index 01 is at frame 150 or later.

use crate::cdtext::CdText;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscTrack {
    /// Index 00 position, if the track has a pregap. Track 1 always starts at frame 0.
    pub pregap: Option<u32>,
    /// Index 01 position.
    pub start: u32,
    /// Index 02 onwards.
    pub indexes: Vec<u32>,
    pub isrc: Option<String>,
    pub copy_permitted: bool,
    pub pre_emphasis: bool,
}

impl DiscTrack {
    /// First position of the track (index 00 if present, else index 01).
    pub fn first(&self) -> u32 {
        self.pregap.unwrap_or(self.start)
    }

    /// Q-channel control nibble shifted into the high bits, with ADR 1.
    pub fn control_byte(&self) -> u8 {
        let mut control = 0u8;
        if self.pre_emphasis {
            control |= 0x1;
        }
        if self.copy_permitted {
            control |= 0x2;
        }
        (control << 4) | 0x01
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disc {
    pub tracks: Vec<DiscTrack>,
    /// Lead-out position, equal to the number of sectors in the program data.
    pub lead_out: u32,
    /// Normalised 13-digit UPC/EAN.
    pub upc: Option<String>,
    pub cdtext: Option<CdText>,
}

impl Disc {
    /// End of track `i` (exclusive): start of the next track's pregap, or the lead-out.
    pub fn track_end(&self, i: usize) -> u32 {
        self.tracks
            .get(i + 1)
            .map_or(self.lead_out, DiscTrack::first)
    }
}
