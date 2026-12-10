pub mod analysis;
pub mod convert;
pub mod mix;
pub mod pcm;
pub mod render;

use std::path::Path;

use crate::Result;
use crate::project::{ChannelMap, Source, SourceInfo};
use pcm::{Encoding, PcmLayout, PcmReader};

/// File extensions accepted for import.
pub const EXTENSIONS: [&str; 10] = [
    "wav", "wave", "bwf", "aif", "aiff", "aifc", "flac", "mp3", "ogg", "oga",
];

/// Reads a file's format. The layout is returned for WAV and AIFF files, which can be read directly.
pub fn probe(path: &Path) -> Result<(SourceInfo, Option<PcmLayout>)> {
    if let Some(layout) = pcm::probe(path)? {
        let info = SourceInfo {
            format: layout.format.to_string(),
            sample_rate: layout.sample_rate,
            channels: layout.channels,
            bits: layout.bits,
            float: layout.encoding == Encoding::Float,
            frames: layout.frames,
        };
        return Ok((info, Some(layout)));
    }
    Ok((convert::probe_compressed(path)?, None))
}

/// Whether a source must be converted to a cache file at `rate` before it can be played.
pub fn needs_conversion(info: &SourceInfo, layout: Option<&PcmLayout>, rate: u32) -> bool {
    layout.is_none() || info.sample_rate != rate
}

/// The layout a source is read with in place: raw CD audio for a DDP image, else its header.
pub fn source_layout(source: &Source) -> Result<Option<PcmLayout>> {
    if let Some(offset) = source.raw_offset {
        let len = std::fs::metadata(&source.path)
            .map_err(|e| crate::Error::Io {
                path: source.path.clone(),
                source: e,
            })?
            .len();
        return Ok(Some(PcmLayout::raw_cd(offset, len)));
    }
    pcm::probe(&source.path)
}

/// Opens the readable form of a source: the converted copy if there is one, otherwise the file.
pub fn open(source: &Source) -> Result<PcmReader> {
    if let Some(c) = &source.converted {
        let layout = pcm::probe(c)?.ok_or_else(|| crate::Error::Audio {
            path: c.clone(),
            reason: "converted file is not a WAV".into(),
        })?;
        // Channel mapping was applied during conversion.
        return PcmReader::open(c, layout, ChannelMap::Both);
    }
    let layout = source_layout(source)?.ok_or_else(|| crate::Error::Audio {
        path: source.path.clone(),
        reason: "needs conversion before use".into(),
    })?;
    if let Some(right) = &source.right {
        return pcm::open_pair(&source.path, right);
    }
    let map = if source.raw_offset.is_some() {
        ChannelMap::Both
    } else {
        source.channel_map
    };
    PcmReader::open(&source.path, layout, map)
}
