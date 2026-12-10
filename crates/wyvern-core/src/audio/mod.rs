pub mod analysis;
pub mod convert;
pub mod mix;
pub mod pcm;

use std::path::Path;

use crate::Result;
use crate::msf::SAMPLE_RATE;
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

/// Whether a source must be converted to a 44.1 kHz cache file before it can be played.
pub fn needs_conversion(info: &SourceInfo, layout: Option<&PcmLayout>) -> bool {
    layout.is_none() || info.sample_rate != SAMPLE_RATE
}

/// Opens the readable form of a source: the converted copy if there is one, otherwise the file.
pub fn open(source: &Source) -> Result<PcmReader> {
    if let Some(offset) = source.raw_offset {
        let len = std::fs::metadata(&source.path)
            .map_err(|e| crate::Error::Io {
                path: source.path.clone(),
                source: e,
            })?
            .len();
        return PcmReader::open(
            &source.path,
            PcmLayout::raw_cd(offset, len),
            ChannelMap::Both,
        );
    }
    if let Some(c) = &source.converted {
        let layout = pcm::probe(c)?.ok_or_else(|| crate::Error::Audio {
            path: c.clone(),
            reason: "converted file is not a WAV".into(),
        })?;
        // Channel mapping was applied during conversion.
        return PcmReader::open(c, layout, ChannelMap::Both);
    }
    let layout = pcm::probe(&source.path)?.ok_or_else(|| crate::Error::Audio {
        path: source.path.clone(),
        reason: "needs conversion before use".into(),
    })?;
    PcmReader::open(&source.path, layout, source.channel_map)
}
