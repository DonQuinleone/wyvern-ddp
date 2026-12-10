//! Markers stored in WAV files (`cue ` chunk with `LIST`/`adtl` labels), for creating CD
//! tracks from markers set in another editor.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::Result;
use crate::error::IoContext;

fn text(b: &[u8]) -> String {
    let b = b.split(|c| *c == 0).next().unwrap_or(&[]);
    String::from_utf8(b.to_vec())
        .unwrap_or_else(|_| b.iter().map(|&c| c as char).collect())
        .trim()
        .to_string()
}

fn u32le(b: &[u8]) -> u32 {
    u32::from_le_bytes(b[..4].try_into().unwrap())
}

/// Markers as (sample frame at the file's own rate, label), in position order. A file without
/// markers, or one that is not a WAV, gives an empty list.
pub fn wav_markers(path: &Path) -> Result<Vec<(u64, String)>> {
    let mut f = File::open(path).at(path)?;
    let len = f.metadata().at(path)?.len();
    let mut head = [0u8; 12];
    if f.read_exact(&mut head).is_err()
        || !matches!(&head[0..4], b"RIFF" | b"RF64")
        || &head[8..12] != b"WAVE"
    {
        return Ok(Vec::new());
    }
    let mut points: Vec<(u32, u64)> = Vec::new();
    let mut labels: HashMap<u32, String> = HashMap::new();
    let mut notes: HashMap<u32, String> = HashMap::new();
    let mut ds64_data = None;
    let mut pos = 12u64;
    while pos + 8 <= len {
        let mut ch = [0u8; 8];
        f.seek(SeekFrom::Start(pos)).at(path)?;
        f.read_exact(&mut ch).at(path)?;
        let mut size = u32le(&ch[4..]) as u64;
        if &ch[0..4] == b"ds64" && size >= 16 {
            let mut b = [0u8; 16];
            f.read_exact(&mut b).at(path)?;
            ds64_data = Some(u64::from_le_bytes(b[8..].try_into().unwrap()));
        }
        if &ch[0..4] == b"data" && size == 0xFFFF_FFFF {
            match ds64_data {
                Some(d) => size = d,
                None => break,
            }
        }
        let wanted = matches!(&ch[0..4], b"cue " | b"LIST");
        if wanted && size <= 1 << 24 {
            let mut body = vec![0u8; size as usize];
            f.read_exact(&mut body).at(path)?;
            if &ch[0..4] == b"cue " && body.len() >= 4 {
                let n = u32le(&body) as usize;
                for p in body[4..].as_chunks::<24>().0.iter().take(n) {
                    let id = u32le(p);
                    let chunk_id = &p[8..12];
                    let offset = u32le(&p[20..]) as u64;
                    let position = if chunk_id == b"data" || chunk_id == [0; 4] {
                        offset
                    } else {
                        u32le(&p[4..]) as u64
                    };
                    points.push((id, position));
                }
            } else if body.starts_with(b"adtl") {
                let mut i = 4;
                while i + 8 <= body.len() {
                    let sub = &body[i..i + 4];
                    let n = u32le(&body[i + 4..]) as usize;
                    let data = &body[i + 8..(i + 8 + n).min(body.len())];
                    if data.len() >= 4 {
                        let id = u32le(data);
                        match sub {
                            b"labl" => {
                                labels.insert(id, text(&data[4..]));
                            }
                            b"note" => {
                                notes.insert(id, text(&data[4..]));
                            }
                            _ => {}
                        }
                    }
                    i += 8 + n + (n & 1);
                }
            }
        }
        pos += 8 + size + (size & 1);
    }
    let mut out: Vec<(u64, String)> = points
        .into_iter()
        .map(|(id, p)| {
            let label = labels
                .remove(&id)
                .or_else(|| notes.remove(&id))
                .unwrap_or_default();
            (p, label)
        })
        .collect();
    out.sort_by_key(|(p, _)| *p);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sub(id: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut v = id.to_vec();
        v.extend_from_slice(&(body.len() as u32).to_le_bytes());
        v.extend_from_slice(body);
        if body.len() % 2 == 1 {
            v.push(0);
        }
        v
    }

    #[test]
    fn reads_cue_points_and_labels() {
        let mut fmt = Vec::new();
        for v in [1u16, 2] {
            fmt.extend_from_slice(&v.to_le_bytes());
        }
        fmt.extend_from_slice(&44_100u32.to_le_bytes());
        fmt.extend_from_slice(&(44_100u32 * 4).to_le_bytes());
        fmt.extend_from_slice(&4u16.to_le_bytes());
        fmt.extend_from_slice(&16u16.to_le_bytes());
        let mut cue = 2u32.to_le_bytes().to_vec();
        for (id, pos) in [(7u32, 88_200u32), (3, 1_000)] {
            cue.extend_from_slice(&id.to_le_bytes());
            cue.extend_from_slice(&pos.to_le_bytes());
            cue.extend_from_slice(b"data");
            cue.extend_from_slice(&[0; 8]);
            cue.extend_from_slice(&pos.to_le_bytes());
        }
        let mut adtl = b"adtl".to_vec();
        adtl.extend(sub(b"labl", b"\x07\0\0\0Chorus\0"));
        adtl.extend(sub(b"note", b"\x03\0\0\0Intro\xe9\0"));
        let mut body = b"WAVE".to_vec();
        body.extend(sub(b"fmt ", &fmt));
        body.extend(sub(b"data", &[0; 400]));
        body.extend(sub(b"cue ", &cue));
        body.extend(sub(b"LIST", &adtl));
        let wav = sub(b"RIFF", &body);
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("markers.wav");
        std::fs::write(&path, wav).unwrap();
        assert_eq!(
            wav_markers(&path).unwrap(),
            vec![
                (1_000, "Introé".to_string()),
                (88_200, "Chorus".to_string())
            ]
        );
    }
}
