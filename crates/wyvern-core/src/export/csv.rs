//! The track table as comma-separated values (RFC 4180).

use crate::cdtext::TextFields;
use crate::msf::Msf;
use crate::project::Project;

/// One row of the PQ table: an index marker of a track.
pub(crate) struct IndexRow {
    pub track: usize,
    pub index: u32,
    pub frame: u32,
    /// Pregap length on index 00, track length on index 01, nothing on index 02 onwards.
    pub duration: Option<u32>,
}

/// Every index of every track in disc order, including track 1's implicit index 00 at 0.
pub(crate) fn index_rows(project: &Project) -> Vec<IndexRow> {
    let disc = project.disc();
    let mut rows = Vec::new();
    for (i, t) in disc.tracks.iter().enumerate() {
        let pregap = if i == 0 { Some(0) } else { t.pregap };
        if let Some(p) = pregap {
            rows.push(IndexRow {
                track: i,
                index: 0,
                frame: p,
                duration: Some(t.start.saturating_sub(p)),
            });
        }
        rows.push(IndexRow {
            track: i,
            index: 1,
            frame: t.start,
            duration: Some(disc.track_end(i).saturating_sub(t.start)),
        });
        for (k, f) in t.indexes.iter().enumerate() {
            rows.push(IndexRow {
                track: i,
                index: k as u32 + 2,
                frame: *f,
                duration: None,
            });
        }
    }
    rows
}

fn field(s: &str) -> String {
    if s.contains([',', '"', '\r', '\n']) || s.starts_with(' ') || s.ends_with(' ') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn line(out: &mut String, cells: &[&str]) {
    let cells: Vec<String> = cells.iter().map(|c| field(c)).collect();
    out.push_str(&cells.join(","));
    out.push_str("\r\n");
}

fn text_cells(t: &TextFields) -> [&str; 6] {
    [
        &t.title,
        &t.performer,
        &t.songwriter,
        &t.composer,
        &t.arranger,
        &t.message,
    ]
}

/// The table with one row for the album and one per index marker (pregaps included). A
/// multi-CD project gets a leading CD column and an album row per CD.
pub fn table_csv(project: &Project) -> String {
    let discs = project.disc_count();
    let mut out = String::new();
    let mut head = vec![
        "Track",
        "Index",
        "CD Time",
        "Duration",
        "UPC/EAN",
        "ISRC",
        "Title",
        "Performer",
        "Songwriter",
        "Composer",
        "Arranger",
        "Message",
    ];
    if discs > 1 {
        head.insert(0, "CD");
    }
    line(&mut out, &head);
    for k in 0..discs {
        let cd = (discs > 1).then(|| (k + 1).to_string());
        disc_rows(&mut out, &project.disc_project(k), cd.as_deref());
    }
    out
}

fn disc_rows(out: &mut String, project: &Project, cd: Option<&str>) {
    let mut line = |cells: Vec<&str>| line(out, &cd.into_iter().chain(cells).collect::<Vec<_>>());
    let disc = project.disc();
    let total = Msf::from_frames(disc.lead_out).to_string();
    let upc = disc.upc.clone().unwrap_or_default();
    let mut album = vec!["Album", "", "", &total, &upc, ""];
    album.extend(text_cells(&project.album.text));
    line(album);
    for row in index_rows(project) {
        let track = format!("{:02}", row.track + 1);
        let index = format!("{:02}", row.index);
        let time = Msf::from_frames(row.frame).to_string();
        let duration = row
            .duration
            .map(|d| Msf::from_frames(d).to_string())
            .unwrap_or_default();
        let empty = TextFields::default();
        let (isrc, text) = if row.index == 1 {
            (
                disc.tracks[row.track].isrc.clone().unwrap_or_default(),
                &project.tracks[row.track].text,
            )
        } else {
            (String::new(), &empty)
        };
        let mut cells = vec![track.as_str(), &index, &time, &duration, "", &isrc];
        cells.extend(text_cells(text));
        line(cells);
    }
}
