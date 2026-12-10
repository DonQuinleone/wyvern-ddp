//! Just enough of JPEG and PNG headers to embed a picture in a PDF or an audio tag.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Jpeg,
    Png,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Image {
    pub kind: Kind,
    pub width: u32,
    pub height: u32,
    /// Colour components (1 grey, 3 RGB, 4 CMYK for JPEG; alpha counted for PNG).
    pub components: u8,
    pub bits: u8,
}

impl Image {
    pub fn mime(&self) -> &'static str {
        match self.kind {
            Kind::Jpeg => "image/jpeg",
            Kind::Png => "image/png",
        }
    }
}

pub(crate) fn inspect(data: &[u8]) -> Option<Image> {
    if data.starts_with(b"\x89PNG\r\n\x1a\n") && data.len() >= 26 && &data[12..16] == b"IHDR" {
        let be = |i: usize| u32::from_be_bytes(data[i..i + 4].try_into().unwrap());
        let components = match data[25] {
            0 => 1,
            2 | 3 => 3,
            4 => 2,
            6 => 4,
            _ => return None,
        };
        return Some(Image {
            kind: Kind::Png,
            width: be(16),
            height: be(20),
            components,
            bits: data[24],
        });
    }
    if !data.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut i = 2;
    while i + 4 <= data.len() {
        if data[i] != 0xFF {
            return None;
        }
        let marker = data[i + 1];
        if marker == 0xFF {
            i += 1;
            continue;
        }
        if (0xD0..=0xD9).contains(&marker) || marker == 0x01 {
            i += 2;
            continue;
        }
        let len = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;
        let is_sof = (0xC0..=0xCF).contains(&marker) && !matches!(marker, 0xC4 | 0xC8 | 0xCC);
        if is_sof && i + 10 <= data.len() {
            return Some(Image {
                kind: Kind::Jpeg,
                bits: data[i + 4],
                height: u16::from_be_bytes([data[i + 5], data[i + 6]]) as u32,
                width: u16::from_be_bytes([data[i + 7], data[i + 8]]) as u32,
                components: data[i + 9],
            });
        }
        i += 2 + len;
    }
    None
}
