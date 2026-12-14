use std::fmt::Write as _;
use std::io::Write as _;

use crate::render::RgbaImage;

pub(crate) struct PdfText {
    pub(crate) x: f64,
    pub(crate) baseline: f64,
    pub(crate) font_size: f64,
    pub(crate) width: f64,
    pub(crate) text: String,
}

pub(crate) struct PdfPage {
    pub(crate) width: f64,
    pub(crate) height: f64,
    pub(crate) image: RgbaImage,
    pub(crate) text: Vec<PdfText>,
}

// https://www.w3.org/TR/css-values-4/#absolute-lengths — 1in is 96px and 72pt.
const PT_PER_PX: f64 = 72.0 / 96.0;

// https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf#page=479 — Helvetica glyph widths for WinAnsi codes 32 to 126, in 1/1000 em.
const HELVETICA_WIDTHS: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667,
    611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500,
    222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];
const DEFAULT_WIDTH: u16 = 556;

// https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf#page=661 — WinAnsiEncoding: Latin-1 plus the 0x80-0x9F punctuation; anything else has no code and prints as "?".
fn win_ansi(ch: char) -> u8 {
    match ch {
        ' '..='~' | '\u{a0}'..='\u{ff}' => u8::try_from(u32::from(ch)).unwrap_or(b'?'),
        '€' => 0x80,
        '‚' => 0x82,
        '„' => 0x84,
        '…' => 0x85,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '–' => 0x96,
        '—' => 0x97,
        '™' => 0x99,
        '\t' | '\n' | '\r' => b' ',
        _ => b'?',
    }
}

fn glyph_width(code: u8) -> u16 {
    code.checked_sub(32)
        .and_then(|index| HELVETICA_WIDTHS.get(usize::from(index)))
        .copied()
        .unwrap_or(DEFAULT_WIDTH)
}

fn number(out: &mut String, value: f64) {
    let value = if value.is_finite() { value } else { 0.0 };
    let text = format!("{value:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    out.push_str(if text == "-0" { "0" } else { text });
}

fn literal_string(out: &mut String, codes: &[u8]) {
    out.push('(');
    for &code in codes {
        match code {
            b'(' | b')' | b'\\' => {
                out.push('\\');
                out.push(char::from(code));
            }
            32..=126 => out.push(char::from(code)),
            _ => {
                let _ = write!(out, "\\{code:03o}");
            }
        }
    }
    out.push(')');
}

// https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf#page=251 — render mode 3 neither fills nor strokes, so the text layer is invisible but still extractable.
fn text_operators(out: &mut String, page_height: f64, text: &PdfText) {
    let codes: Vec<u8> = text.text.chars().map(win_ansi).collect();
    if codes.is_empty() || text.font_size <= 0.0 {
        return;
    }
    let size = text.font_size * PT_PER_PX;
    let natural: f64 = codes
        .iter()
        .map(|&code| f64::from(glyph_width(code)) / 1000.0 * size)
        .sum();
    let horizontal = if natural > 0.0 && text.width > 0.0 {
        (text.width * PT_PER_PX / natural * 100.0).clamp(1.0, 1000.0)
    } else {
        100.0
    };
    out.push_str("BT 3 Tr /F1 ");
    number(out, size);
    out.push_str(" Tf ");
    number(out, horizontal);
    out.push_str(" Tz 1 0 0 1 ");
    number(out, text.x * PT_PER_PX);
    out.push(' ');
    number(out, page_height - text.baseline * PT_PER_PX);
    out.push_str(" Tm ");
    literal_string(out, &codes);
    out.push_str(" Tj ET\n");
}

fn flate(data: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    let _ = encoder.write_all(data);
    encoder.finish().unwrap_or_default()
}

fn opaque_rgb(image: &RgbaImage) -> Vec<u8> {
    let mut rgb = Vec::with_capacity(image.data.len() / 4 * 3);
    for pixel in image.data.as_chunks::<4>().0 {
        let alpha = u16::from(pixel[3]);
        for &channel in &pixel[..3] {
            let over_white = (u16::from(channel) * alpha + 255 * (255 - alpha) + 127) / 255;
            rgb.push(u8::try_from(over_white).unwrap_or(u8::MAX));
        }
    }
    rgb
}

const TILE: u32 = 16;
const WHITE: [u8; 3] = [255, 255, 255];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tile {
    Flat([u8; 3]),
    Mixed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Region {
    pub(crate) x: u32,
    pub(crate) y: u32,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) fill: Option<[u8; 3]>,
}

struct Raster<'a> {
    rgb: &'a [u8],
    width: u32,
    height: u32,
}

impl Raster<'_> {
    fn pixel(&self, x: u32, y: u32) -> [u8; 3] {
        let index = (y as usize * self.width as usize + x as usize) * 3;
        [self.rgb[index], self.rgb[index + 1], self.rgb[index + 2]]
    }

    fn tile(&self, tile_x: u32, tile_y: u32) -> Tile {
        let (x0, y0) = (tile_x * TILE, tile_y * TILE);
        let (x1, y1) = ((x0 + TILE).min(self.width), (y0 + TILE).min(self.height));
        let first = self.pixel(x0, y0);
        for y in y0..y1 {
            for x in x0..x1 {
                if self.pixel(x, y) != first {
                    return Tile::Mixed;
                }
            }
        }
        Tile::Flat(first)
    }

    fn crop(&self, region: Region) -> Vec<u8> {
        let mut out = Vec::with_capacity(region.width as usize * region.height as usize * 3);
        for y in region.y..region.y + region.height {
            let start = (y as usize * self.width as usize + region.x as usize) * 3;
            out.extend_from_slice(&self.rgb[start..start + region.width as usize * 3]);
        }
        out
    }
}

// https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf#page=133 — flat-colour areas become rectangle fills and only the remaining tiles are images, so viewers decode as few pixels as possible; white is the page itself.
pub(crate) fn regions(rgb: &[u8], width: u32, height: u32) -> Vec<Region> {
    let raster = Raster { rgb, width, height };
    let (columns, rows) = (width.div_ceil(TILE), height.div_ceil(TILE));
    let mut done: Vec<Region> = Vec::new();
    let mut open: Vec<Region> = Vec::new();
    for row in 0..rows {
        let y = row * TILE;
        let row_height = TILE.min(height - y);
        let mut spans: Vec<Region> = Vec::new();
        for column in 0..columns {
            let x = column * TILE;
            let fill = match raster.tile(column, row) {
                Tile::Flat(color) if color == WHITE => continue,
                Tile::Flat(color) => Some(color),
                Tile::Mixed => None,
            };
            let tile_width = TILE.min(width - x);
            match spans.last_mut() {
                Some(span) if span.fill == fill && span.x + span.width == x => {
                    span.width += tile_width;
                }
                _ => spans.push(Region {
                    x,
                    y,
                    width: tile_width,
                    height: row_height,
                    fill,
                }),
            }
        }
        let mut next_open = Vec::with_capacity(spans.len());
        for span in spans {
            if let Some(index) = open.iter().position(|region| {
                region.x == span.x && region.width == span.width && region.fill == span.fill
            }) {
                let mut region = open.swap_remove(index);
                region.height += span.height;
                next_open.push(region);
            } else {
                next_open.push(span);
            }
        }
        done.append(&mut open);
        open = next_open;
    }
    done.append(&mut open);
    done
}

struct Writer {
    bytes: Vec<u8>,
    offsets: Vec<usize>,
}

impl Writer {
    fn reserve(&mut self) -> usize {
        self.offsets.push(0);
        self.offsets.len()
    }

    fn object(&mut self, id: usize, dictionary: &str, stream: Option<&[u8]>) {
        self.offsets[id - 1] = self.bytes.len();
        let _ = write!(self.bytes, "{id} 0 obj\n{dictionary}\n");
        if let Some(stream) = stream {
            self.bytes.extend_from_slice(b"stream\n");
            self.bytes.extend_from_slice(stream);
            self.bytes.extend_from_slice(b"\nendstream\n");
        }
        self.bytes.extend_from_slice(b"endobj\n");
    }
}

fn color_component(out: &mut String, value: u8) {
    number(out, f64::from(value) / 255.0);
}

fn write_page(writer: &mut Writer, page: &PdfPage, parent: usize, font: usize) -> usize {
    let page_id = writer.reserve();
    let content_id = writer.reserve();
    let (width, height) = (page.width * PT_PER_PX, page.height * PT_PER_PX);
    let rgb = opaque_rgb(&page.image);
    let raster = Raster {
        rgb: &rgb,
        width: page.image.width,
        height: page.image.height,
    };
    let mut content = String::from("q ");
    number(&mut content, width / f64::from(page.image.width.max(1)));
    content.push_str(" 0 0 ");
    number(&mut content, -height / f64::from(page.image.height.max(1)));
    content.push_str(" 0 ");
    number(&mut content, height);
    content.push_str(" cm\n");
    let mut images = String::new();
    for region in regions(&rgb, page.image.width, page.image.height) {
        if let Some([red, green, blue]) = region.fill {
            color_component(&mut content, red);
            content.push(' ');
            color_component(&mut content, green);
            content.push(' ');
            color_component(&mut content, blue);
            let _ = writeln!(
                content,
                " rg {} {} {} {} re f",
                region.x, region.y, region.width, region.height
            );
        } else {
            let image_id = writer.reserve();
            let pixels = flate(&raster.crop(region));
            writer.object(
                    image_id,
                    &format!(
                        "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>",
                        region.width,
                        region.height,
                        pixels.len()
                    ),
                    Some(&pixels),
                );
            let _ = write!(images, " /Im{image_id} {image_id} 0 R");
            let _ = writeln!(
                content,
                "q {} 0 0 -{} {} {} cm /Im{image_id} Do Q",
                region.width,
                region.height,
                region.x,
                region.y + region.height
            );
        }
    }
    content.push_str("Q\n");
    for text in &page.text {
        text_operators(&mut content, height, text);
    }
    let mut media_box = String::new();
    number(&mut media_box, width);
    media_box.push(' ');
    number(&mut media_box, height);
    writer.object(
        page_id,
        &format!(
            "<< /Type /Page /Parent {parent} 0 R /MediaBox [0 0 {media_box}] /Resources << /XObject <<{images} >> /Font << /F1 {font} 0 R >> >> /Contents {content_id} 0 R >>"
        ),
        None,
    );
    let content = flate(content.as_bytes());
    writer.object(
        content_id,
        &format!("<< /Length {} /Filter /FlateDecode >>", content.len()),
        Some(&content),
    );
    page_id
}

// https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf#page=48 — each page is the raster of the whole page box plus an invisible text layer; page sizes are CSS pixels.
pub(crate) fn write_pdf(pages: &[PdfPage]) -> Vec<u8> {
    let mut writer = Writer {
        bytes: b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec(),
        offsets: Vec::new(),
    };
    let catalog = writer.reserve();
    let parent = writer.reserve();
    let font = writer.reserve();
    writer.object(
        catalog,
        &format!("<< /Type /Catalog /Pages {parent} 0 R >>"),
        None,
    );
    writer.object(
        font,
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
        None,
    );
    let kids: Vec<String> = pages
        .iter()
        .map(|page| format!("{} 0 R", write_page(&mut writer, page, parent, font)))
        .collect();
    writer.object(
        parent,
        &format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            pages.len()
        ),
        None,
    );
    let xref = writer.bytes.len();
    let count = writer.offsets.len() + 1;
    let _ = write!(writer.bytes, "xref\n0 {count}\n0000000000 65535 f \n");
    for offset in &writer.offsets {
        let _ = writeln!(writer.bytes, "{offset:010} 00000 n ");
    }
    let _ = write!(
        writer.bytes,
        "trailer\n<< /Size {count} /Root {catalog} 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    );
    writer.bytes
}

#[cfg(test)]
mod tests {
    use super::{PdfPage, PdfText, write_pdf};
    use crate::render::RgbaImage;

    fn page(text: &str) -> PdfPage {
        PdfPage {
            width: 96.0,
            height: 48.0,
            image: RgbaImage {
                width: 2,
                height: 1,
                data: vec![0, 0, 0, 255, 255, 255, 255, 0],
            },
            text: vec![PdfText {
                x: 8.0,
                baseline: 20.0,
                font_size: 16.0,
                width: 30.0,
                text: text.to_owned(),
            }],
        }
    }

    // https://w3c.github.io/webdriver-bidi/#command-browsingContext-print — the result is a complete PDF document.
    #[test]
    fn writes_a_parseable_skeleton() {
        let bytes = write_pdf(&[page("Hi (there)"), page("Page 2")]);
        let find = |needle: &[u8]| {
            bytes
                .windows(needle.len())
                .rposition(|window| window == needle)
                .expect("needle")
        };
        assert!(bytes.starts_with(b"%PDF-"));
        assert!(bytes.ends_with(b"%%EOF\n"));
        let xref = find(b"\nxref\n") + 1;
        let trailer = String::from_utf8_lossy(&bytes[xref..]).into_owned();
        assert!(trailer.contains("/Size 10 /Root 1 0 R"));
        let startxref: usize = trailer
            .split("startxref\n")
            .nth(1)
            .and_then(|rest| rest.lines().next())
            .and_then(|line| line.parse().ok())
            .expect("startxref");
        assert_eq!(startxref, xref);
        let entries: Vec<&str> = trailer
            .lines()
            .skip(3)
            .take_while(|line| line.ends_with(" n "))
            .collect();
        assert_eq!(entries.len(), 9);
        for (index, line) in entries.iter().enumerate() {
            let offset: usize = line[..10].parse().expect("offset");
            assert!(bytes[offset..].starts_with(format!("{} 0 obj", index + 1).as_bytes()));
        }
        let objects = String::from_utf8_lossy(&bytes);
        assert!(objects.contains("/Count 2"));
        assert!(objects.contains("/MediaBox [0 0 72 36]"));
    }

    // https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf#page=133
    #[test]
    fn splits_a_raster_into_fills_and_images() {
        let (width, height) = (40, 20);
        let mut rgb = vec![255; width * height * 3];
        for y in 0..height {
            for x in 16..32 {
                rgb[(y * width + x) * 3..(y * width + x) * 3 + 3].copy_from_slice(&[0, 0, 0]);
            }
        }
        rgb[(18 * width + 35) * 3] = 0;
        let mut found = super::regions(&rgb, 40, 20);
        found.sort_by_key(|region| (region.y, region.x));
        assert_eq!(
            found,
            vec![
                super::Region {
                    x: 16,
                    y: 0,
                    width: 16,
                    height: 20,
                    fill: Some([0, 0, 0])
                },
                super::Region {
                    x: 32,
                    y: 16,
                    width: 8,
                    height: 4,
                    fill: None
                },
            ]
        );
    }

    // https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf#page=661 — text outside WinAnsi is replaced, and string delimiters are escaped.
    #[test]
    fn escapes_text() {
        let mut out = String::new();
        super::literal_string(
            &mut out,
            &"a(b)\\é—中"
                .chars()
                .map(super::win_ansi)
                .collect::<Vec<_>>(),
        );
        assert_eq!(out, "(a\\(b\\)\\\\\\351\\227?)");
    }
}
