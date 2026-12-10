//! The PQ sheet: an A4 PDF listing every track and index with its absolute CD time, for the
//! pressing plant. Text is set in the PDF standard fonts Helvetica and Helvetica-Bold, so no
//! font is embedded and text is limited to the Windows-1252 (Latin-1) character set.

use std::fs;
use std::path::{Path, PathBuf};

use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, Str, TextStr};
use serde::{Deserialize, Serialize};

use super::csv::index_rows;
use super::image::{self, Kind};
use crate::error::IoContext;
use crate::msf::Msf;
use crate::project::Project;
use crate::{Error, Result};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PqSheetOptions {
    /// JPEG or PNG shown top right.
    pub logo: Option<PathBuf>,
    pub logo_height_mm: f32,
    /// Free text under the header, such as "Prepared by: …". Line breaks are kept.
    pub custom_text: String,
    /// Shown as "Created with", such as "Wyvern DDP 0.1.0".
    pub created_by: String,
    /// (CD number, number of CDs) for one CD of a multi-CD project.
    pub disc_number: Option<(usize, usize)>,
}

impl Default for PqSheetOptions {
    fn default() -> Self {
        Self {
            logo: None,
            logo_height_mm: 25.0,
            custom_text: String::new(),
            created_by: format!("Wyvern DDP {}", env!("CARGO_PKG_VERSION")),
            disc_number: None,
        }
    }
}

const PAGE_W: f32 = 595.28;
const PAGE_H: f32 = 841.89;
const MARGIN: f32 = 45.0;
const TOP: f32 = PAGE_H - 50.0;
const BOTTOM: f32 = 64.0;
const ROW: f32 = 12.0;
const TABLE_SIZE: f32 = 9.0;
/// Column left edges: Track, Index, Start, Duration, ISRC, Flags, Title/Performer.
const COLS: [f32; 7] = [45.0, 77.0, 109.0, 163.0, 217.0, 293.0, 343.0];
const RIGHT: f32 = PAGE_W - MARGIN;

/// Advance widths (1/1000 em) of characters 32 to 126 in Helvetica and Helvetica-Bold.
#[rustfmt::skip]
const HELVETICA: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278,
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556,
    1015, 667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778,
    667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 278, 278, 278, 469, 556,
    333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556,
    556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];
#[rustfmt::skip]
const HELVETICA_BOLD: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278,
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, 611,
    975, 722, 722, 722, 722, 667, 611, 778, 722, 278, 556, 722, 611, 833, 722, 778,
    667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 333, 278, 333, 584, 556,
    333, 556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556, 278, 889, 611, 611,
    611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, 389, 280, 389, 584,
];

/// Encodes text as Windows-1252, the standard fonts' WinAnsiEncoding.
fn win_ansi(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| match c {
            ' '..='~' | '\u{A0}'..='\u{FF}' => c as u8,
            '€' => 0x80,
            '‚' => 0x82,
            '„' => 0x84,
            '…' => 0x85,
            'Š' => 0x8A,
            'Œ' => 0x8C,
            'Ž' => 0x8E,
            '‘' => 0x91,
            '’' => 0x92,
            '“' => 0x93,
            '”' => 0x94,
            '•' => 0x95,
            '–' => 0x96,
            '—' => 0x97,
            '™' => 0x99,
            'š' => 0x9A,
            'œ' => 0x9C,
            'ž' => 0x9E,
            'Ÿ' => 0x9F,
            '\t' => b' ',
            _ => b'?',
        })
        .collect()
}

fn char_width(b: u8, bold: bool) -> f32 {
    let w = match b {
        32..=126 => (if bold { HELVETICA_BOLD } else { HELVETICA })[(b - 32) as usize],
        0x85 | 0x97 | 0x99 | 0x8C | 0x9C => 1000,
        0xC0..=0xDE => 722,
        _ => 556,
    };
    w as f32 / 1000.0
}

fn width(text: &[u8], bold: bool, size: f32) -> f32 {
    text.iter().map(|b| char_width(*b, bold)).sum::<f32>() * size
}

/// Cuts text to `max` points, ending with an ellipsis when shortened.
fn fit(text: &str, bold: bool, size: f32, max: f32) -> Vec<u8> {
    let mut b = win_ansi(text);
    if width(&b, bold, size) <= max {
        return b;
    }
    let ellipsis = char_width(0x85, bold) * size;
    while !b.is_empty() && width(&b, bold, size) + ellipsis > max {
        b.pop();
    }
    while b.last() == Some(&b' ') {
        b.pop();
    }
    b.push(0x85);
    b
}

/// Breaks text into lines no wider than `max`, keeping explicit line breaks.
fn wrap(text: &str, size: f32, max: f32) -> Vec<Vec<u8>> {
    let mut lines = Vec::new();
    for para in text.lines() {
        let mut line: Vec<u8> = Vec::new();
        for word in para.split(' ') {
            let w = win_ansi(word);
            let mut candidate = line.clone();
            if !candidate.is_empty() {
                candidate.push(b' ');
            }
            candidate.extend_from_slice(&w);
            if width(&candidate, false, size) <= max || line.is_empty() {
                line = candidate;
            } else {
                lines.push(std::mem::replace(&mut line, w));
            }
        }
        lines.push(line);
    }
    lines
        .into_iter()
        .map(|l| {
            let s: String = l.iter().map(|&b| b as char).collect();
            if width(&l, false, size) > max {
                fit(&s, false, size, max)
            } else {
                l
            }
        })
        .collect()
}

enum Op {
    Text {
        x: f32,
        y: f32,
        size: f32,
        bold: bool,
        gray: f32,
        text: Vec<u8>,
    },
    Line {
        y: f32,
        width: f32,
        gray: f32,
    },
    Logo {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    },
}

struct Layout {
    pages: Vec<Vec<Op>>,
    y: f32,
}

impl Layout {
    fn text(&mut self, x: f32, size: f32, bold: bool, text: Vec<u8>) {
        self.text_gray(x, size, bold, 0.0, text);
    }

    fn text_gray(&mut self, x: f32, size: f32, bold: bool, gray: f32, text: Vec<u8>) {
        let y = self.y;
        self.ops().push(Op::Text {
            x,
            y,
            size,
            bold,
            gray,
            text,
        });
    }

    fn rule(&mut self, y: f32, width: f32, gray: f32) {
        self.ops().push(Op::Line { y, width, gray });
    }

    fn ops(&mut self) -> &mut Vec<Op> {
        self.pages.last_mut().unwrap()
    }

    fn new_page(&mut self) {
        self.pages.push(Vec::new());
        self.y = TOP - TABLE_SIZE;
    }

    fn table_header(&mut self) {
        let heads = [
            "Track",
            "Index",
            "Start",
            "Duration",
            "ISRC",
            "Flags",
            "Title / Performer",
        ];
        for (x, h) in COLS.iter().zip(heads) {
            self.text(*x, TABLE_SIZE, true, win_ansi(h));
        }
        self.rule(self.y - 4.0, 0.8, 0.0);
        self.y -= ROW + 4.0;
    }
}

struct Logo {
    data: Vec<u8>,
    jpeg: bool,
    gray: bool,
    alpha: Option<Vec<u8>>,
    width: u32,
    height: u32,
}

fn load_logo(path: &Path) -> Result<Logo> {
    let bad = |reason: &str| Error::Project(format!("logo {}: {reason}", path.display()));
    let data = fs::read(path).at(path)?;
    let info = image::inspect(&data).ok_or_else(|| bad("the logo must be a JPEG or PNG"))?;
    if info.kind == Kind::Jpeg {
        if !matches!(info.components, 1 | 3) || info.bits != 8 {
            return Err(bad("only 8-bit greyscale or RGB JPEG logos are supported"));
        }
        return Ok(Logo {
            gray: info.components == 1,
            data,
            jpeg: true,
            alpha: None,
            width: info.width,
            height: info.height,
        });
    }
    let mut decoder = png::Decoder::new(std::io::Cursor::new(&data));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| bad(&e.to_string()))?;
    let mut buf = vec![0; reader.output_buffer_size().unwrap_or(0)];
    let out = reader
        .next_frame(&mut buf)
        .map_err(|e| bad(&e.to_string()))?;
    let pixels = &buf[..out.buffer_size()];
    let (colors, has_alpha) = match out.color_type {
        png::ColorType::Grayscale => (1, false),
        png::ColorType::GrayscaleAlpha => (1, true),
        png::ColorType::Rgb => (3, false),
        png::ColorType::Rgba => (3, true),
        png::ColorType::Indexed => return Err(bad("unexpected palette PNG after expansion")),
    };
    let stride = colors + has_alpha as usize;
    let mut color = Vec::with_capacity(pixels.len());
    let mut alpha = Vec::new();
    for px in pixels.chunks_exact(stride) {
        color.extend_from_slice(&px[..colors]);
        if has_alpha {
            alpha.push(px[colors]);
        }
    }
    Ok(Logo {
        data: miniz_oxide::deflate::compress_to_vec_zlib(&color, 6),
        jpeg: false,
        gray: colors == 1,
        alpha: has_alpha.then(|| miniz_oxide::deflate::compress_to_vec_zlib(&alpha, 6)),
        width: out.width,
        height: out.height,
    })
}

fn flags(copy: bool, pre: bool) -> &'static str {
    match (copy, pre) {
        (true, true) => "Copy, Pre",
        (true, false) => "Copy",
        (false, true) => "Pre",
        (false, false) => "",
    }
}

/// Writes the PQ sheet PDF of a single CD to `path`. For a multi-CD project, pass one
/// [`Project::disc_project`] and set [`PqSheetOptions::disc_number`].
pub fn write_pq_sheet(project: &Project, path: &Path, opts: &PqSheetOptions) -> Result<()> {
    let logo = opts.logo.as_deref().map(load_logo).transpose()?;
    let disc = project.disc();
    let mut l = Layout {
        pages: vec![Vec::new()],
        y: TOP - 16.0,
    };

    let mut text_right = RIGHT;
    let mut logo_bottom = TOP;
    if let Some(lg) = &logo {
        let mut h = opts.logo_height_mm.max(1.0) * 72.0 / 25.4;
        let mut w = h * lg.width as f32 / lg.height.max(1) as f32;
        if w > 220.0 {
            h *= 220.0 / w;
            w = 220.0;
        }
        l.ops().push(Op::Logo {
            x: RIGHT - w,
            y: TOP - h,
            w,
            h,
        });
        text_right = RIGHT - w - 12.0;
        logo_bottom = TOP - h;
    }

    let title_size = 16.0;
    l.text(
        MARGIN,
        title_size,
        true,
        fit(
            "CD Tracklist / PQ Sheet",
            true,
            title_size,
            text_right - MARGIN,
        ),
    );
    l.y -= 26.0;

    let size = 10.0;
    let value_x = MARGIN + 75.0;
    let now = chrono::Local::now().format("%Y-%m-%d %H:%M").to_string();
    let a = &project.album.text;
    let disc_number = opts.disc_number.map(|(n, of)| format!("{n} of {of}"));
    let mut fields = vec![
        ("Title:", a.title.as_str()),
        ("Performer:", a.performer.as_str()),
        ("UPC/EAN:", disc.upc.as_deref().unwrap_or("")),
        ("Date:", now.as_str()),
    ];
    if let Some(n) = &disc_number {
        fields.insert(2, ("CD:", n.as_str()));
    }
    if !opts.created_by.is_empty() {
        fields.push(("Created with:", opts.created_by.as_str()));
    }
    for (label, value) in fields {
        l.text(MARGIN, size, false, win_ansi(label));
        l.text(
            value_x,
            size,
            false,
            fit(value, false, size, text_right - value_x),
        );
        l.y -= 14.0;
    }
    if !opts.custom_text.trim().is_empty() {
        l.y -= 8.0;
        for line in wrap(opts.custom_text.trim_end(), size, text_right - MARGIN) {
            l.text(MARGIN, size, false, line);
            l.y -= 14.0;
        }
    }
    l.y = l.y.min(logo_bottom - 14.0) - 10.0;
    l.table_header();

    let rows = index_rows(project);
    let mut start = 0;
    while start < rows.len() {
        let track = rows[start].track;
        let end = rows[start..]
            .iter()
            .position(|r| r.track != track)
            .map_or(rows.len(), |n| start + n);
        let group = &rows[start..end];
        let t = &project.tracks[track];
        let dt = &disc.tracks[track];
        let first_text_row = group.iter().position(|r| r.index == 1).unwrap_or(0);
        let mut text_lines: Vec<(Vec<u8>, f32)> = Vec::new();
        let tw = RIGHT - COLS[6];
        if !t.text.title.is_empty() {
            text_lines.push((fit(&t.text.title, false, TABLE_SIZE, tw), 0.0));
        }
        if !t.text.performer.is_empty() {
            text_lines.push((fit(&t.text.performer, false, TABLE_SIZE, tw), 0.4));
        }
        let lines = group.len().max(first_text_row + text_lines.len());
        let height = lines as f32 * ROW + 4.0;
        let page_rows = (TOP - TABLE_SIZE - ROW - 4.0 - BOTTOM) / ROW;
        if l.y - height < BOTTOM && (lines as f32) < page_rows {
            l.new_page();
            l.table_header();
        }
        for k in 0..lines {
            if l.y < BOTTOM {
                l.new_page();
                l.table_header();
            }
            if let Some(r) = group.get(k) {
                l.text(
                    COLS[0],
                    TABLE_SIZE,
                    false,
                    format!("{:02}", track + 1).into(),
                );
                l.text(COLS[1], TABLE_SIZE, false, format!("{:02}", r.index).into());
                l.text(
                    COLS[2],
                    TABLE_SIZE,
                    false,
                    Msf::from_frames(r.frame).to_string().into(),
                );
                if let Some(d) = r.duration {
                    l.text(
                        COLS[3],
                        TABLE_SIZE,
                        false,
                        Msf::from_frames(d).to_string().into(),
                    );
                }
                if r.index == 0 && t.hidden_audio && track == 0 {
                    l.text(COLS[5], TABLE_SIZE, false, win_ansi("Hidden"));
                }
                if r.index == 1 {
                    if let Some(isrc) = &dt.isrc {
                        l.text(COLS[4], TABLE_SIZE, false, win_ansi(isrc));
                    }
                    let f = flags(dt.copy_permitted, dt.pre_emphasis);
                    l.text(COLS[5], TABLE_SIZE, false, win_ansi(f));
                }
            }
            if let Some((text, gray)) = k
                .checked_sub(first_text_row)
                .and_then(|n| text_lines.get(n))
            {
                l.text_gray(COLS[6], TABLE_SIZE, false, *gray, text.clone());
            }
            l.y -= ROW;
        }
        l.rule(l.y + ROW - 4.0, 0.3, 0.6);
        l.y -= 4.0;
        start = end;
    }

    if l.y - 3.0 * ROW < BOTTOM {
        l.new_page();
    }
    l.text(COLS[0], TABLE_SIZE, true, win_ansi("Lead-out"));
    l.text(
        COLS[2],
        TABLE_SIZE,
        true,
        Msf::from_frames(disc.lead_out).to_string().into(),
    );
    l.rule(l.y - 4.0, 0.8, 0.0);
    l.y -= ROW + 10.0;
    let n = disc.tracks.len();
    let summary = format!(
        "{n} audio track{}, total time {}",
        if n == 1 { "" } else { "s" },
        Msf::from_frames(disc.lead_out)
    );
    l.text(MARGIN, size, true, win_ansi(&summary));
    if project.tracks.first().is_some_and(|t| t.hidden_audio) {
        l.y -= 14.0;
        l.text(
            MARGIN,
            size,
            false,
            win_ansi("Track 1 has hidden audio in its pregap (index 00), before index 01."),
        );
    }

    let pdf = render(&l.pages, logo.as_ref(), project);
    fs::write(path, pdf).at(path)
}

fn render(pages: &[Vec<Op>], logo: Option<&Logo>, project: &Project) -> Vec<u8> {
    let mut pdf = Pdf::new();
    let catalog = Ref::new(1);
    let tree = Ref::new(2);
    let regular = Ref::new(3);
    let bold = Ref::new(4);
    let image = Ref::new(5);
    let mask = Ref::new(6);
    let info = Ref::new(7);
    let first_page = 8;
    let page_ids: Vec<Ref> = (0..pages.len())
        .map(|i| Ref::new(first_page + 2 * i as i32))
        .collect();

    pdf.catalog(catalog).pages(tree);
    pdf.pages(tree)
        .kids(page_ids.iter().copied())
        .count(pages.len() as i32);
    for (id, name) in [(regular, "Helvetica"), (bold, "Helvetica-Bold")] {
        pdf.type1_font(id)
            .base_font(Name(name.as_bytes()))
            .encoding_predefined(Name(b"WinAnsiEncoding"));
    }
    let mut title = String::from("PQ sheet");
    if !project.album.text.title.is_empty() {
        title = format!("{title}: {}", project.album.text.title);
    }
    pdf.document_info(info)
        .title(TextStr(&title))
        .producer(TextStr("Wyvern DDP"));

    if let Some(lg) = logo {
        let mut x = pdf.image_xobject(image, &lg.data);
        x.filter(if lg.jpeg {
            Filter::DctDecode
        } else {
            Filter::FlateDecode
        });
        x.width(lg.width as i32);
        x.height(lg.height as i32);
        if lg.gray {
            x.color_space().device_gray();
        } else {
            x.color_space().device_rgb();
        }
        x.bits_per_component(8);
        if lg.alpha.is_some() {
            x.s_mask(mask);
        }
        x.finish();
        if let Some(alpha) = &lg.alpha {
            let mut m = pdf.image_xobject(mask, alpha);
            m.filter(Filter::FlateDecode);
            m.width(lg.width as i32);
            m.height(lg.height as i32);
            m.color_space().device_gray();
            m.bits_per_component(8);
        }
    }

    for (n, (ops, id)) in pages.iter().zip(&page_ids).enumerate() {
        let content_id = Ref::new(id.get() + 1);
        let mut c = Content::new();
        for op in ops {
            match op {
                Op::Text {
                    x,
                    y,
                    size,
                    bold,
                    gray,
                    text,
                } => {
                    c.set_fill_gray(*gray);
                    c.begin_text();
                    c.set_font(Name(if *bold { b"F2" } else { b"F1" }), *size);
                    c.next_line(*x, *y);
                    c.show(Str(text));
                    c.end_text();
                }
                Op::Line { y, width, gray } => {
                    c.set_stroke_gray(*gray);
                    c.set_line_width(*width);
                    c.move_to(MARGIN, *y);
                    c.line_to(RIGHT, *y);
                    c.stroke();
                }
                Op::Logo { x, y, w, h } => {
                    c.save_state();
                    c.transform([*w, 0.0, 0.0, *h, *x, *y]);
                    c.x_object(Name(b"Im1"));
                    c.restore_state();
                }
            }
        }
        let footer = win_ansi(&format!("Page {} of {}", n + 1, pages.len()));
        let fw = width(&footer, false, 8.0);
        c.set_fill_gray(0.4);
        c.begin_text();
        c.set_font(Name(b"F1"), 8.0);
        c.next_line((PAGE_W - fw) / 2.0, 36.0);
        c.show(Str(&footer));
        c.end_text();
        let data = miniz_oxide::deflate::compress_to_vec_zlib(&c.finish(), 6);
        pdf.stream(content_id, &data).filter(Filter::FlateDecode);

        let mut page = pdf.page(*id);
        page.parent(tree)
            .media_box(Rect::new(0.0, 0.0, PAGE_W, PAGE_H))
            .contents(content_id);
        let mut res = page.resources();
        res.fonts()
            .pair(Name(b"F1"), regular)
            .pair(Name(b"F2"), bold);
        if logo.is_some() {
            res.x_objects().pair(Name(b"Im1"), image);
        }
    }
    pdf.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_and_wraps_text() {
        assert_eq!(win_ansi("Café – “Ö”"), b"Caf\xe9 \x96 \x93\xd6\x94");
        let long = "An exceptionally long title that cannot fit in the column";
        let cut = fit(long, false, 9.0, 100.0);
        assert!(width(&cut, false, 9.0) <= 100.0);
        assert_eq!(cut.last(), Some(&0x85));
        let lines = wrap("Prepared by: Example Mastering\nSecond line", 10.0, 120.0);
        assert!(lines.len() >= 3);
        assert!(lines.iter().all(|l| width(l, false, 10.0) <= 120.0));
    }
}
