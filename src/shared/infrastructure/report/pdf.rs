use std::borrow::Cow;
use std::fmt::Write as FmtWrite;
use std::io::Write;
use std::sync::OnceLock;

use flate2::Compression;
use flate2::write::ZlibEncoder;

const MARGIN: f32 = 40.0;
const ROW_HEIGHT: f32 = 15.0;
const HEADER_HEIGHT: f32 = 18.0;
const FONT_SIZE: f32 = 8.0;
const PAGE_WIDTH: f32 = 842.0;
const PAGE_HEIGHT: f32 = 595.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone)]
pub struct Column {
    pub header: String,
    pub weight: f32,
    pub align: Align,
}

impl Column {
    pub fn new(header: &str, weight: f32, align: Align) -> Self {
        Self {
            header: header.to_owned(),
            weight,
            align,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TableSection {
    pub title: String,
    pub rows: Vec<Vec<String>>,
    pub total: Option<Vec<String>>,
}

pub fn columns(headers: &[&str], weights: Option<&[f32]>) -> Vec<Column> {
    headers
        .iter()
        .enumerate()
        .map(|(index, header)| {
            let weight = weights.and_then(|list| list.get(index).copied()).unwrap_or(1.0);
            Column::new(header, weight, Align::Left)
        })
        .collect()
}

pub(crate) fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 8);
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            '\n' | '\r' | '\t' => out.push(' '),
            ch if ch.is_ascii() && !ch.is_ascii_control() => out.push(ch),
            ch if (ch as u32) >= 0xA0 && (ch as u32) <= 0xFF => {
                out.push_str(&format!("\\{:03o}", ch as u32));
            }
            '–' | '—' => out.push('-'),
            '“' | '”' => out.push('"'),
            '‘' | '’' => out.push('\''),
            '…' => out.push_str("..."),
            '€' => out.push_str("EUR"),
            _ => out.push('?'),
        }
    }
    out
}

fn helvetica_width(ch: char) -> f32 {
    match ch {
        ' ' => 278.0,
        '!' => 278.0,
        '"' => 355.0,
        '#' => 556.0,
        '$' => 556.0,
        '%' => 889.0,
        '&' => 667.0,
        '\'' => 191.0,
        '(' => 333.0,
        ')' => 333.0,
        '*' => 389.0,
        '+' => 584.0,
        ',' => 278.0,
        '-' => 333.0,
        '.' => 278.0,
        '/' => 278.0,
        ':' => 278.0,
        ';' => 278.0,
        '<' => 584.0,
        '=' => 584.0,
        '>' => 584.0,
        '?' => 556.0,
        '@' => 1015.0,
        'A' => 667.0,
        'B' => 667.0,
        'C' => 722.0,
        'D' => 722.0,
        'E' => 667.0,
        'F' => 611.0,
        'G' => 778.0,
        'H' => 722.0,
        'I' => 278.0,
        'J' => 500.0,
        'K' => 667.0,
        'L' => 556.0,
        'M' => 833.0,
        'N' => 722.0,
        'O' => 778.0,
        'P' => 667.0,
        'Q' => 778.0,
        'R' => 722.0,
        'S' => 667.0,
        'T' => 611.0,
        'U' => 722.0,
        'V' => 667.0,
        'W' => 944.0,
        'X' => 667.0,
        'Y' => 667.0,
        'Z' => 611.0,
        '[' => 278.0,
        '\\' => 278.0,
        ']' => 278.0,
        '^' => 469.0,
        '_' => 556.0,
        '`' => 333.0,
        'a' => 556.0,
        'b' => 556.0,
        'c' => 500.0,
        'd' => 556.0,
        'e' => 556.0,
        'f' => 278.0,
        'g' => 556.0,
        'h' => 556.0,
        'i' => 222.0,
        'j' => 222.0,
        'k' => 500.0,
        'l' => 222.0,
        'm' => 833.0,
        'n' => 556.0,
        'o' => 556.0,
        'p' => 556.0,
        'q' => 556.0,
        'r' => 333.0,
        's' => 500.0,
        't' => 278.0,
        'u' => 556.0,
        'v' => 500.0,
        'w' => 722.0,
        'x' => 500.0,
        'y' => 500.0,
        'z' => 500.0,
        '{' => 334.0,
        '|' => 260.0,
        '}' => 334.0,
        '~' => 584.0,
        '0'..='9' => 556.0,
        _ => 556.0,
    }
}

fn char_width(ch: char, bold: bool) -> f32 {
    let width = helvetica_width(ch) / 1000.0;
    if bold { width * 1.04 } else { width }
}

pub(crate) fn text_width(value: &str, size: f32, bold: bool) -> f32 {
    value.chars().map(|ch| char_width(ch, bold)).sum::<f32>() * size
}

fn truncate<'a>(value: &'a str, size: f32, bold: bool, max_width: f32) -> Cow<'a, str> {
    let has_control = value.chars().any(|ch| ch.is_control());
    if !has_control && text_width(value, size, bold) <= max_width {
        return Cow::Borrowed(value);
    }
    let text: String = if has_control {
        value.chars().filter(|ch| !ch.is_control()).collect()
    } else {
        value.to_owned()
    };
    if text_width(&text, size, bold) <= max_width {
        return Cow::Owned(text);
    }
    let ellipsis = "...";
    let limit = (max_width - text_width(ellipsis, size, bold)).max(0.0);
    let mut result = String::with_capacity(text.len());
    let mut used = 0.0;
    for ch in text.chars() {
        let width = char_width(ch, bold) * size;
        if used + width > limit {
            break;
        }
        result.push(ch);
        used += width;
    }
    result.push_str(ellipsis);
    Cow::Owned(result)
}

fn push_escaped(stream: &mut String, value: &str) {
    if value
        .bytes()
        .all(|byte| byte.is_ascii() && byte >= 0x20 && !matches!(byte, b'\\' | b'(' | b')'))
    {
        stream.push_str(value);
        return;
    }
    for ch in value.chars() {
        match ch {
            '\\' => stream.push_str("\\\\"),
            '(' => stream.push_str("\\("),
            ')' => stream.push_str("\\)"),
            '\n' | '\r' | '\t' => stream.push(' '),
            ch if ch.is_ascii() && !ch.is_ascii_control() => stream.push(ch),
            ch if (ch as u32) >= 0xA0 && (ch as u32) <= 0xFF => {
                let _ = write!(stream, "\\{:03o}", ch as u32);
            }
            '–' | '—' => stream.push('-'),
            '“' | '”' => stream.push('"'),
            '‘' | '’' => stream.push('\''),
            '…' => stream.push_str("..."),
            '€' => stream.push_str("EUR"),
            _ => stream.push('?'),
        }
    }
}

pub(crate) fn decode_png(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>, Vec<u8>)> {
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().ok()?;
    let mut buffer = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buffer).ok()?;
    let data = &buffer[..info.buffer_size()];
    let (width, height) = (info.width, info.height);
    match info.color_type {
        png::ColorType::Rgba => {
            let mut rgb = Vec::with_capacity((width * height * 3) as usize);
            let mut alpha = Vec::with_capacity((width * height) as usize);
            for pixel in data.chunks_exact(4) {
                rgb.extend_from_slice(&pixel[0..3]);
                alpha.push(pixel[3]);
            }
            Some((width, height, rgb, alpha))
        }
        png::ColorType::Rgb => {
            let alpha = vec![255u8; (width * height) as usize];
            Some((width, height, data.to_vec(), alpha))
        }
        _ => None,
    }
}

static LOGO: OnceLock<Option<(u32, u32, Vec<u8>, Vec<u8>)>> = OnceLock::new();
static LOGO_COMPRESSED: OnceLock<Option<(u32, u32, Vec<u8>, Vec<u8>)>> = OnceLock::new();

fn decode_logo() -> Option<&'static (u32, u32, Vec<u8>, Vec<u8>)> {
    LOGO.get_or_init(|| decode_png(include_bytes!("parsun-logo.png")))
        .as_ref()
}

pub(crate) fn compressed_logo() -> Option<&'static (u32, u32, Vec<u8>, Vec<u8>)> {
    LOGO_COMPRESSED
        .get_or_init(|| {
            decode_logo().map(|(width, height, rgb, alpha)| (*width, *height, compress(rgb), compress(alpha)))
        })
        .as_ref()
}

pub(crate) fn compress(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
    let _ = encoder.write_all(bytes);
    encoder.finish().unwrap_or_default()
}

pub(crate) fn compress_many(inputs: &[&[u8]]) -> Vec<Vec<u8>> {
    if inputs.len() < 2 {
        return inputs.iter().map(|bytes| compress(bytes)).collect();
    }
    let workers = std::thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(1)
        .min(inputs.len());
    if workers <= 1 {
        return inputs.iter().map(|bytes| compress(bytes)).collect();
    }
    let chunk_size = inputs.len().div_ceil(workers);
    std::thread::scope(|scope| {
        let handles: Vec<_> = inputs
            .chunks(chunk_size)
            .map(|chunk| scope.spawn(move || chunk.iter().map(|bytes| compress(bytes)).collect::<Vec<_>>()))
            .collect();
        let mut output = Vec::with_capacity(inputs.len());
        for handle in handles {
            match handle.join() {
                Ok(chunk) => output.extend(chunk),
                Err(_) => return inputs.iter().map(|bytes| compress(bytes)).collect(),
            }
        }
        output
    })
}

struct Content {
    stream: String,
}

impl Content {
    fn new() -> Self {
        Self {
            stream: String::with_capacity(4096),
        }
    }

    fn with_capacity(capacity: usize) -> Self {
        Self {
            stream: String::with_capacity(capacity),
        }
    }

    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, rgb: (f32, f32, f32)) {
        let _ = writeln!(
            self.stream,
            "{:.3} {:.3} {:.3} rg {:.2} {:.2} {:.2} {:.2} re f",
            rgb.0 / 255.0,
            rgb.1 / 255.0,
            rgb.2 / 255.0,
            x,
            y,
            w,
            h
        );
    }

    fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, rgb: (f32, f32, f32)) {
        let _ = writeln!(
            self.stream,
            "{:.3} {:.3} {:.3} RG 0.3 w {:.2} {:.2} m {:.2} {:.2} l S",
            rgb.0 / 255.0,
            rgb.1 / 255.0,
            rgb.2 / 255.0,
            x1,
            y1,
            x2,
            y2
        );
    }

    fn text(
        &mut self,
        value: &str,
        x: f32,
        y: f32,
        size: f32,
        bold: bool,
        rgb: (f32, f32, f32),
        max_width: f32,
        align: Align,
    ) {
        let font = if bold { "/F2" } else { "/F1" };
        let text = truncate(value, size, bold, max_width.max(4.0));
        let draw_x = match align {
            Align::Left => x,
            Align::Center => x + (max_width - text_width(&text, size, bold)) / 2.0,
            Align::Right => x + max_width - text_width(&text, size, bold),
        };
        let _ = write!(
            self.stream,
            "BT {font} {size:.2} Tf {:.3} {:.3} {:.3} rg {:.2} {:.2} Td (",
            rgb.0 / 255.0,
            rgb.1 / 255.0,
            rgb.2 / 255.0,
            draw_x,
            y
        );
        push_escaped(&mut self.stream, &text);
        self.stream.push_str(") Tj ET\n");
    }

    fn image(&mut self, name: &str, x: f32, y: f32, w: f32, h: f32) {
        let _ = writeln!(self.stream, "q {:.2} 0 0 {:.2} {:.2} {:.2} cm /{name} Do Q", w, h, x, y);
    }
}

fn widths(columns: &[Column]) -> Vec<f32> {
    let content_width = PAGE_WIDTH - 2.0 * MARGIN;
    let sum: f32 = columns.iter().map(|column| column.weight.max(0.1)).sum();
    columns
        .iter()
        .map(|column| column.weight.max(0.1) / sum * content_width)
        .collect()
}

fn widths_for(columns: &[Column], total_width: f32) -> Vec<f32> {
    let sum: f32 = columns.iter().map(|column| column.weight.max(0.1)).sum();
    columns
        .iter()
        .map(|column| column.weight.max(0.1) / sum * total_width)
        .collect()
}

fn rows_that_fit(table_top: f32) -> usize {
    let available = table_top - HEADER_HEIGHT - (MARGIN + 40.0);
    ((available / ROW_HEIGHT).floor() as usize).max(1)
}

#[allow(clippy::too_many_arguments)]
fn build_table_page(
    page_index: usize,
    page_count: usize,
    page_rows: &[Vec<String>],
    is_last: bool,
    logo: Option<&'static (u32, u32, Vec<u8>, Vec<u8>)>,
    title: &str,
    subtitle: Option<&str>,
    columns: &[Column],
    column_widths: &[f32],
    trailing: &[String],
    content_width: f32,
    table_top: f32,
) -> Content {
    let mut content = Content::with_capacity(4096);
    let first = page_index == 0;
    if first {
        if let Some((image_width, image_height, _, _)) = logo {
            let draw_height = 125.0 * (*image_height as f32) / (*image_width as f32);
            let logo_y = PAGE_HEIGHT - MARGIN - 45.0 + (45.0 - draw_height) / 2.0;
            content.image("Logo", MARGIN, logo_y, 125.0, draw_height);
        }
        content.text(
            title,
            MARGIN,
            PAGE_HEIGHT - MARGIN - 70.0,
            18.0,
            true,
            (0.0, 0.0, 0.0),
            content_width,
            Align::Left,
        );
        if let Some(subtitle) = subtitle {
            content.text(
                subtitle,
                MARGIN,
                PAGE_HEIGHT - MARGIN - 88.0,
                9.0,
                false,
                (80.0, 80.0, 80.0),
                content_width,
                Align::Left,
            );
        }
    }
    content.rect(
        MARGIN,
        table_top - HEADER_HEIGHT,
        content_width,
        HEADER_HEIGHT,
        (30.0, 30.0, 30.0),
    );
    let mut x = MARGIN;
    for (index, column) in columns.iter().enumerate() {
        let width = column_widths[index];
        content.text(
            &column.header,
            x + 4.0,
            table_top - HEADER_HEIGHT + 5.0,
            9.0,
            true,
            (255.0, 255.0, 255.0),
            width - 8.0,
            Align::Center,
        );
        x += width;
    }
    let mut y = table_top - HEADER_HEIGHT - ROW_HEIGHT + 4.0;
    for (row_in_page, row) in page_rows.iter().enumerate() {
        if row_in_page % 2 != 0 {
            content.rect(MARGIN, y - 4.0, content_width, ROW_HEIGHT, (245.0, 245.0, 245.0));
        }
        let mut column_x = MARGIN;
        for (index, column) in columns.iter().enumerate() {
            let width = column_widths[index];
            let value = row.get(index).map(String::as_str).unwrap_or("");
            content.text(
                value,
                column_x + 4.0,
                y,
                FONT_SIZE,
                false,
                (0.0, 0.0, 0.0),
                width - 8.0,
                column.align,
            );
            column_x += width;
        }
        content.line(MARGIN, y - 4.0, MARGIN + content_width, y - 4.0, (220.0, 220.0, 220.0));
        y -= ROW_HEIGHT;
    }
    if is_last && !trailing.is_empty() {
        let mut line_y = y - 6.0;
        for line in trailing {
            if line.trim().is_empty() {
                line_y -= ROW_HEIGHT;
                continue;
            }
            content.text(
                line,
                MARGIN,
                line_y,
                10.0,
                true,
                (0.0, 0.0, 0.0),
                content_width,
                Align::Right,
            );
            line_y -= ROW_HEIGHT;
        }
    }
    content.text(
        &format!("Página {} de {}", page_index + 1, page_count),
        MARGIN,
        MARGIN - 20.0,
        8.0,
        false,
        (128.0, 128.0, 128.0),
        content_width,
        Align::Center,
    );
    content
}

pub fn render_table(
    title: &str,
    subtitle: Option<&str>,
    columns: &[Column],
    rows: &[Vec<String>],
    trailing: &[String],
) -> Vec<u8> {
    let logo = compressed_logo();
    let column_widths = widths(columns);
    let content_width = PAGE_WIDTH - 2.0 * MARGIN;
    let first_table_top = PAGE_HEIGHT - MARGIN - 120.0;
    let next_table_top = PAGE_HEIGHT - MARGIN - 10.0;
    let first_rows = rows_that_fit(first_table_top);
    let next_rows = rows_that_fit(next_table_top);
    let page_count = if rows.len() <= first_rows {
        1
    } else {
        1 + (rows.len() - first_rows + next_rows - 1) / next_rows
    };

    let page_slices: Vec<(usize, &[Vec<String>], bool)> = (0..page_count)
        .map(|page_index| {
            let (start, capacity) = if page_index == 0 {
                (0, first_rows)
            } else {
                (first_rows + (page_index - 1) * next_rows, next_rows)
            };
            let end = (start + capacity).min(rows.len());
            let page_rows = if start < end { &rows[start..end] } else { &rows[0..0] };
            let is_last = end >= rows.len();
            (page_index, page_rows, is_last)
        })
        .collect();
    let build = |page_index: usize, page_rows: &[Vec<String>], is_last: bool| {
        let table_top = if page_index == 0 {
            first_table_top
        } else {
            next_table_top
        };
        build_table_page(
            page_index,
            page_count,
            page_rows,
            is_last,
            logo,
            title,
            subtitle,
            columns,
            &column_widths,
            trailing,
            content_width,
            table_top,
        )
    };
    let workers = std::thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(1)
        .min(page_count.max(1));
    let pages: Vec<Content> = if page_count < 4 || workers <= 1 {
        page_slices
            .iter()
            .map(|(page_index, page_rows, is_last)| build(*page_index, page_rows, *is_last))
            .collect()
    } else {
        let chunk_size = page_count.div_ceil(workers);
        let parallel = std::thread::scope(|scope| {
            let handles: Vec<_> = page_slices
                .chunks(chunk_size)
                .map(|chunk| {
                    scope.spawn(move || {
                        chunk
                            .iter()
                            .map(|(page_index, page_rows, is_last)| build(*page_index, page_rows, *is_last))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            let mut output = Vec::with_capacity(page_count);
            for handle in handles {
                match handle.join() {
                    Ok(chunk) => output.extend(chunk),
                    Err(_) => return None,
                }
            }
            Some(output)
        });
        parallel.unwrap_or_else(|| {
            page_slices
                .iter()
                .map(|(page_index, page_rows, is_last)| build(*page_index, page_rows, *is_last))
                .collect()
        })
    };

    assemble_pdf(&pages, logo)
}

fn assemble_pdf(pages: &[Content], logo: Option<&'static (u32, u32, Vec<u8>, Vec<u8>)>) -> Vec<u8> {
    let pages_count = pages.len();
    let font_regular_id = 3u32;
    let font_bold_id = 4u32;
    let first_page_id = 5u32;
    let logo_base_id = first_page_id + (pages_count as u32) * 2;
    let (logo_rgb_id, logo_alpha_id) = if logo.is_some() {
        (Some(logo_base_id), Some(logo_base_id + 1))
    } else {
        (None, None)
    };

    let mut objects: Vec<Vec<u8>> = Vec::new();
    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    let kids = (0..pages_count)
        .map(|index| format!("{} 0 R", first_page_id + (index as u32) * 2))
        .collect::<Vec<_>>()
        .join(" ");
    objects.push(format!("<< /Type /Pages /Kids [{kids}] /Count {pages_count} >>").into_bytes());
    objects.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec());
    objects.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".to_vec());

    let page_streams: Vec<&[u8]> = pages.iter().map(|content| content.stream.as_bytes()).collect();
    let compressed_streams = compress_many(&page_streams);
    for (index, content) in pages.iter().enumerate() {
        let page_id = first_page_id + (index as u32) * 2;
        let content_id = page_id + 1;
        let xobjects = match logo_rgb_id {
            Some(id) => format!("/XObject << /Logo {id} 0 R >>"),
            None => String::new(),
        };
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_WIDTH} {PAGE_HEIGHT}] /Resources << /Font << /F1 {font_regular_id} 0 R /F2 {font_bold_id} 0 R >> {xobjects} >> /Contents {content_id} 0 R >>"
            )
            .into_bytes(),
        );
        let stream = &compressed_streams[index];
        let mut body = format!("<< /Filter /FlateDecode /Length {} >>\nstream\n", stream.len()).into_bytes();
        body.extend_from_slice(stream);
        body.extend_from_slice(b"endstream");
        objects.push(body);
    }

    if let Some((width, height, rgb, alpha)) = logo {
        if let (Some(rgb_id), Some(alpha_id)) = (logo_rgb_id, logo_alpha_id) {
            let _ = (rgb_id, alpha_id);
            let rgb_compressed = rgb.to_vec();
            let alpha_compressed = alpha.to_vec();
            objects.push(
                format!(
                    "<< /Type /XObject /Subtype /Image /Width {width} /Height {height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /SMask {} 0 R /Length {} >>\nstream\n",
                    logo_alpha_id.unwrap(),
                    rgb_compressed.len()
                )
                .into_bytes()
                .into_iter()
                .chain(rgb_compressed)
                .chain(b"\nendstream".iter().copied())
                .collect(),
            );
            objects.push(
                format!(
                    "<< /Type /XObject /Subtype /Image /Width {width} /Height {height} /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",
                    alpha_compressed.len()
                )
                .into_bytes()
                .into_iter()
                .chain(alpha_compressed)
                .chain(b"\nendstream".iter().copied())
                .collect(),
            );
        }
    }

    let mut pdf: Vec<u8> = b"%PDF-1.4\n".to_vec();
    let mut offsets: Vec<usize> = Vec::with_capacity(objects.len());
    for (index, object) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        pdf.extend_from_slice(object);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref_offset = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for offset in offsets {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    pdf
}

struct SectionedPages<'a> {
    pages: Vec<Content>,
    current: Content,
    y: f32,
    logo: Option<&'static (u32, u32, Vec<u8>, Vec<u8>)>,
    content_width: f32,
    column_widths: &'a [f32],
}

impl<'a> SectionedPages<'a> {
    fn new(
        logo: Option<&'static (u32, u32, Vec<u8>, Vec<u8>)>,
        title: &str,
        subtitle: Option<&str>,
        content_width: f32,
        column_widths: &'a [f32],
    ) -> Self {
        let first_table_top = PAGE_HEIGHT - MARGIN - 120.0;
        let mut current = Content::new();
        if let Some((image_width, image_height, _, _)) = logo {
            let draw_height = 125.0 * (*image_height as f32) / (*image_width as f32);
            let logo_y = PAGE_HEIGHT - MARGIN - 45.0 + (45.0 - draw_height) / 2.0;
            current.image("Logo", MARGIN, logo_y, 125.0, draw_height);
        }
        current.text(
            title,
            MARGIN,
            PAGE_HEIGHT - MARGIN - 70.0,
            18.0,
            true,
            (0.0, 0.0, 0.0),
            content_width,
            Align::Left,
        );
        if let Some(subtitle) = subtitle {
            current.text(
                subtitle,
                MARGIN,
                PAGE_HEIGHT - MARGIN - 88.0,
                9.0,
                false,
                (80.0, 80.0, 80.0),
                content_width,
                Align::Left,
            );
        }
        Self {
            pages: Vec::new(),
            current,
            y: first_table_top,
            logo,
            content_width,
            column_widths,
        }
    }

    fn fits(&self, needed: f32) -> bool {
        self.y - needed >= MARGIN + 40.0
    }

    fn new_page(&mut self) {
        let fresh = Content::new();
        let old = std::mem::replace(&mut self.current, fresh);
        self.pages.push(old);
        self.y = PAGE_HEIGHT - MARGIN - 10.0;
    }

    fn draw_section_title(&mut self, title: &str) {
        self.current.text(
            title,
            MARGIN,
            self.y - 11.0,
            9.0,
            true,
            (0.0, 0.0, 0.0),
            self.content_width,
            Align::Left,
        );
        self.y -= 16.0;
    }

    fn draw_header(&mut self, columns: &[Column]) {
        let top = self.y;
        self.current.rect(
            MARGIN,
            top - HEADER_HEIGHT,
            self.content_width,
            HEADER_HEIGHT,
            (30.0, 30.0, 30.0),
        );
        let mut x = MARGIN;
        for (index, column) in columns.iter().enumerate() {
            let width = self.column_widths[index];
            self.current.text(
                &column.header,
                x + 4.0,
                top - HEADER_HEIGHT + 5.0,
                9.0,
                true,
                (255.0, 255.0, 255.0),
                width - 8.0,
                column.align,
            );
            x += width;
        }
        self.y -= HEADER_HEIGHT;
    }

    fn draw_row(&mut self, row: &[String], columns: &[Column], zebra: bool, bold: bool) {
        let top = self.y;
        if zebra {
            self.current.rect(
                MARGIN,
                top - ROW_HEIGHT,
                self.content_width,
                ROW_HEIGHT,
                (245.0, 245.0, 245.0),
            );
        }
        let mut x = MARGIN;
        for (index, column) in columns.iter().enumerate() {
            let width = self.column_widths[index];
            let value = row.get(index).map(String::as_str).unwrap_or("");
            self.current.text(
                value,
                x + 4.0,
                top - ROW_HEIGHT + 4.0,
                FONT_SIZE,
                bold,
                (0.0, 0.0, 0.0),
                width - 8.0,
                column.align,
            );
            x += width;
        }
        self.current.line(
            MARGIN,
            top - ROW_HEIGHT,
            MARGIN + self.content_width,
            top - ROW_HEIGHT,
            (220.0, 220.0, 220.0),
        );
        self.y -= ROW_HEIGHT;
    }

    fn draw_total(&mut self, total: &[String], columns: &[Column]) {
        let top = self.y;
        self.current
            .rect(MARGIN, top - 17.0, self.content_width, 17.0, (235.0, 235.0, 235.0));
        let mut x = MARGIN;
        for (index, column) in columns.iter().enumerate() {
            let width = self.column_widths[index];
            let value = total.get(index).map(String::as_str).unwrap_or("");
            self.current.text(
                value,
                x + 4.0,
                top - 17.0 + 4.0,
                FONT_SIZE,
                true,
                (0.0, 0.0, 0.0),
                width - 8.0,
                column.align,
            );
            x += width;
        }
        self.current.line(
            MARGIN,
            top - 17.0,
            MARGIN + self.content_width,
            top - 17.0,
            (180.0, 180.0, 180.0),
        );
        self.y -= 17.0;
    }

    fn draw_section(&mut self, section: &TableSection, columns: &[Column]) {
        if !self.fits(16.0 + HEADER_HEIGHT + ROW_HEIGHT) {
            self.new_page();
        }
        self.draw_section_title(&section.title);
        self.draw_header(columns);
        for (index, row) in section.rows.iter().enumerate() {
            if !self.fits(ROW_HEIGHT) {
                self.new_page();
                self.draw_section_title(&section.title);
                self.draw_header(columns);
            }
            self.draw_row(row, columns, index % 2 != 0, false);
        }
        if let Some(total) = &section.total {
            if !self.fits(17.0) {
                self.new_page();
                self.draw_section_title(&section.title);
                self.draw_header(columns);
            }
            self.draw_total(total, columns);
        }
        self.y -= 10.0;
    }

    fn finish(mut self) -> Vec<u8> {
        self.pages.push(self.current);
        let page_count = self.pages.len();
        for (index, page) in self.pages.iter_mut().enumerate() {
            page.text(
                &format!("Página {} de {}", index + 1, page_count),
                MARGIN,
                MARGIN - 20.0,
                8.0,
                false,
                (128.0, 128.0, 128.0),
                self.content_width,
                Align::Center,
            );
        }
        assemble_pdf(&self.pages, self.logo)
    }
}

pub fn render_sectioned_table(
    title: &str,
    subtitle: Option<&str>,
    columns: &[Column],
    sections: &[TableSection],
    trailing: &[String],
) -> Vec<u8> {
    let logo = compressed_logo();
    let column_widths = widths(columns);
    let content_width = PAGE_WIDTH - 2.0 * MARGIN;
    let mut builder = SectionedPages::new(logo, title, subtitle, content_width, &column_widths);
    for section in sections {
        builder.draw_section(section, columns);
    }
    for line in trailing {
        if !builder.fits(15.0) {
            builder.new_page();
        }
        builder.current.text(
            line,
            MARGIN,
            builder.y - 10.0,
            10.0,
            true,
            (0.0, 0.0, 0.0),
            content_width,
            Align::Right,
        );
        builder.y -= 15.0;
    }
    builder.finish()
}

pub fn render_lines(title: &str, lines: &[String]) -> Vec<u8> {
    let columns = vec![Column::new("Detalle", 1.0, Align::Left)];
    let rows: Vec<Vec<String>> = lines.iter().map(|line| vec![line.clone()]).collect();
    let subtitle = format!("Generado el {}", laravel::time::today());
    render_table(title, Some(&subtitle), &columns, &rows, &[])
}

pub fn render(title: &str, headers: &[&str], rows: &[Vec<String>]) -> Vec<u8> {
    let columns = columns(headers, None);
    let subtitle = format!("Generado el {}", laravel::time::today());
    render_table(title, Some(&subtitle), &columns, rows, &[])
}

pub fn render_weighted(
    title: &str,
    headers: &[&str],
    rows: &[Vec<String>],
    weights: &[f32],
    trailing: &[String],
) -> Vec<u8> {
    let columns = columns(headers, Some(weights));
    let subtitle = format!("Generado el {}", laravel::time::today());
    render_table(title, Some(&subtitle), &columns, rows, trailing)
}

#[derive(Debug, Clone)]
pub struct InfoItem {
    pub label: String,
    pub value: String,
}

impl InfoItem {
    pub fn new(label: &str, value: impl Into<String>) -> Self {
        Self {
            label: label.to_owned(),
            value: value.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum DocBlock {
    SectionTitle(String),
    InfoGrid(Vec<InfoItem>),
    Table {
        columns: Vec<Column>,
        rows: Vec<Vec<String>>,
    },
    Totals(Vec<InfoItem>),
    Text(String),
    Space(f32),
}

pub struct DocumentSpec {
    pub right_title: String,
    pub right_subtitle: String,
    pub right_extra: Vec<String>,
    pub blocks: Vec<DocBlock>,
}

fn wrap_text(value: &str, size: f32, max_width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in value.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_owned()
        } else {
            format!("{current} {word}")
        };
        if text_width(&candidate, size, false) > max_width && !current.is_empty() {
            lines.push(current);
            current = word.to_owned();
        } else {
            current = candidate;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

pub fn render_document(spec: &DocumentSpec) -> Vec<u8> {
    let portrait_width = 595.0f32;
    let portrait_height = 842.0f32;
    let margin = 40.0f32;
    let content_width = portrait_width - 2.0 * margin;
    let logo = compressed_logo();

    let mut pages: Vec<Content> = Vec::new();
    let mut current = Content::new();
    let mut y = portrait_height - margin - 45.0 - 20.0;

    if let Some((image_width, image_height, _, _)) = logo {
        let draw_height = 125.0 * (*image_height as f32) / (*image_width as f32);
        let logo_y = portrait_height - margin - 45.0 + (45.0 - draw_height) / 2.0;
        current.image("Logo", margin, logo_y, 125.0, draw_height);
    }
    let right_width = 250.0;
    let right_x = portrait_width - margin - right_width;
    let mut right_y = portrait_height - margin - 22.0;
    current.text(
        &spec.right_title,
        right_x,
        right_y,
        11.0,
        true,
        (0.0, 0.0, 0.0),
        right_width,
        Align::Right,
    );
    if !spec.right_subtitle.is_empty() {
        right_y -= 14.0;
        current.text(
            &spec.right_subtitle,
            right_x,
            right_y,
            10.0,
            false,
            (80.0, 80.0, 80.0),
            right_width,
            Align::Right,
        );
    }
    for extra in &spec.right_extra {
        right_y -= 14.0;
        current.text(
            extra,
            right_x,
            right_y,
            10.0,
            false,
            (80.0, 80.0, 80.0),
            right_width,
            Align::Right,
        );
    }

    let mut new_page = |pages: &mut Vec<Content>, current: &mut Content| {
        let next = Content::new();
        let old = std::mem::replace(current, next);
        pages.push(old);
        let mut fresh = Content::new();
        std::mem::swap(current, &mut fresh);
        let _ = fresh;
        portrait_height - margin - 10.0
    };

    let ensure_space = |needed: f32, y: &mut f32, pages: &mut Vec<Content>, current: &mut Content| {
        if *y - needed < margin {
            let mut fresh = Content::new();
            std::mem::swap(current, &mut fresh);
            pages.push(fresh);
            *y = portrait_height - margin - 10.0;
        }
    };

    for block in &spec.blocks {
        match block {
            DocBlock::SectionTitle(title) => {
                ensure_space(30.0, &mut y, &mut pages, &mut current);
                y -= 16.0;
                current.text(
                    title,
                    margin,
                    y,
                    11.0,
                    true,
                    (0.0, 0.0, 0.0),
                    content_width,
                    Align::Left,
                );
                current.line(margin, y - 4.0, margin + content_width, y - 4.0, (200.0, 200.0, 200.0));
                y -= 18.0;
            }
            DocBlock::InfoGrid(items) => {
                let gap = 8.0;
                let cell_width = (content_width - gap) / 2.0;
                let cell_height = 30.0;
                for pair in items.chunks(2) {
                    ensure_space(cell_height + 4.0, &mut y, &mut pages, &mut current);
                    for (index, item) in pair.iter().enumerate() {
                        let x = margin + index as f32 * (cell_width + gap);
                        let bottom = y - cell_height;
                        current.rect(x, bottom, cell_width, cell_height, (245.0, 245.0, 245.0));
                        current.line(x, bottom, x + cell_width, bottom, (200.0, 200.0, 200.0));
                        current.line(x, y, x + cell_width, y, (200.0, 200.0, 200.0));
                        current.line(x, bottom, x, y, (200.0, 200.0, 200.0));
                        current.line(x + cell_width, bottom, x + cell_width, y, (200.0, 200.0, 200.0));
                        current.text(
                            &item.label,
                            x + 8.0,
                            bottom + 11.0,
                            10.0,
                            true,
                            (0.0, 0.0, 0.0),
                            cell_width - 16.0,
                            Align::Left,
                        );
                        let label_width = text_width(&item.label, 10.0, true);
                        current.text(
                            &item.value,
                            x + 8.0 + label_width + 2.0,
                            bottom + 11.0,
                            10.0,
                            false,
                            (0.0, 0.0, 0.0),
                            (cell_width - 16.0 - label_width - 2.0).max(4.0),
                            Align::Left,
                        );
                    }
                    y -= cell_height + 4.0;
                }
                y -= 4.0;
            }
            DocBlock::Table { columns, rows } => {
                let widths = widths_for(columns, content_width);
                let header_height = 18.0;
                let line_height = 13.5;
                let draw_header = |content: &mut Content, top: f32| {
                    content.rect(
                        margin,
                        top - header_height,
                        content_width,
                        header_height,
                        (30.0, 30.0, 30.0),
                    );
                    let mut x = margin;
                    for (index, column) in columns.iter().enumerate() {
                        content.text(
                            &column.header,
                            x + 4.0,
                            top - header_height + 5.0,
                            9.0,
                            true,
                            (255.0, 255.0, 255.0),
                            widths[index] - 8.0,
                            Align::Center,
                        );
                        x += widths[index];
                    }
                };
                ensure_space(header_height + 19.0, &mut y, &mut pages, &mut current);
                let mut table_top = y;
                draw_header(&mut current, table_top);
                let mut row_top = table_top - header_height;
                let mut row_index = 0usize;
                for row in rows {
                    let mut wrapped_cells: Vec<Vec<String>> = Vec::with_capacity(columns.len());
                    let mut max_lines = 1usize;
                    for (index, column) in columns.iter().enumerate() {
                        let value = row.get(index).map(String::as_str).unwrap_or("");
                        let lines = wrap_text(value, 9.0, (widths[index] - 10.0).max(10.0));
                        max_lines = max_lines.max(lines.len());
                        wrapped_cells.push(lines);
                    }
                    let row_height = max_lines as f32 * line_height + 11.0;
                    if row_top - row_height < margin + 10.0 {
                        let mut fresh = Content::new();
                        std::mem::swap(&mut current, &mut fresh);
                        pages.push(fresh);
                        y = portrait_height - margin - 10.0;
                        table_top = y;
                        draw_header(&mut current, table_top);
                        row_top = table_top - header_height;
                        row_index = 0;
                    }
                    if row_index % 2 != 0 {
                        current.rect(
                            margin,
                            row_top - row_height,
                            content_width,
                            row_height,
                            (245.0, 245.0, 245.0),
                        );
                    }
                    let mut x = margin;
                    for (index, column) in columns.iter().enumerate() {
                        let lines = &wrapped_cells[index];
                        for (line_index, line) in lines.iter().enumerate() {
                            if line.is_empty() {
                                continue;
                            }
                            let baseline = row_top - 13.0 - line_index as f32 * line_height;
                            current.text(
                                line,
                                x + 4.0,
                                baseline,
                                9.0,
                                false,
                                (0.0, 0.0, 0.0),
                                widths[index] - 8.0,
                                column.align,
                            );
                        }
                        x += widths[index];
                    }
                    row_top -= row_height;
                    row_index += 1;
                }
                y = row_top - 6.0;
            }
            DocBlock::Totals(items) => {
                let width = content_width * 0.45;
                let x = margin + content_width - width;
                let row_height = 20.0;
                ensure_space(row_height * items.len() as f32, &mut y, &mut pages, &mut current);
                let top = y;
                let mut row_top = top;
                current.line(x, top, x + width, top, (200.0, 200.0, 200.0));
                for (index, item) in items.iter().enumerate() {
                    let is_total = index + 1 == items.len();
                    current.line(
                        x,
                        row_top - row_height,
                        x + width,
                        row_top - row_height,
                        (200.0, 200.0, 200.0),
                    );
                    let baseline = row_top - row_height + 6.0;
                    current.text(
                        &item.label,
                        x + 6.0,
                        baseline,
                        9.0,
                        true,
                        (0.0, 0.0, 0.0),
                        width * 0.55,
                        Align::Left,
                    );
                    let color = if is_total { (34.0, 139.0, 34.0) } else { (0.0, 0.0, 0.0) };
                    current.text(
                        &item.value,
                        x + width * 0.45,
                        baseline,
                        9.0,
                        true,
                        color,
                        width * 0.55 - 6.0,
                        Align::Right,
                    );
                    row_top -= row_height;
                }
                current.line(x, row_top, x + width, row_top, (200.0, 200.0, 200.0));
                current.line(x, row_top, x, top, (200.0, 200.0, 200.0));
                current.line(x + width, row_top, x + width, top, (200.0, 200.0, 200.0));
                y = row_top - 8.0;
            }
            DocBlock::Text(text) => {
                let lines = wrap_text(text, 10.0, content_width);
                for line in lines {
                    ensure_space(14.0, &mut y, &mut pages, &mut current);
                    current.text(
                        &line,
                        margin,
                        y,
                        10.0,
                        false,
                        (80.0, 80.0, 80.0),
                        content_width,
                        Align::Left,
                    );
                    y -= 14.0;
                }
            }
            DocBlock::Space(amount) => {
                y -= *amount;
            }
        }
    }
    pages.push(current);

    let page_count = pages.len();
    let font_regular_id = 3u32;
    let font_bold_id = 4u32;
    let first_page_id = 5u32;
    let logo_rgb_id = first_page_id + (page_count as u32) * 2;
    let has_logo = logo.is_some();
    let mut objects: Vec<Vec<u8>> = Vec::new();
    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    let kids = (0..page_count)
        .map(|index| format!("{} 0 R", first_page_id + (index as u32) * 2))
        .collect::<Vec<_>>()
        .join(" ");
    objects.push(format!("<< /Type /Pages /Kids [{kids}] /Count {page_count} >>").into_bytes());
    objects.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec());
    objects.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".to_vec());

    for (index, page) in pages.iter_mut().enumerate() {
        let footer_text = format!("Página {} de {}", index + 1, page_count);
        let _ = write!(
            page.stream,
            "BT /F1 8 Tf 0.5 0.5 0.5 rg 1 0 0 1 {:.2} 20 Tm (",
            margin + content_width / 2.0 - text_width(&footer_text, 8.0, false) / 2.0
        );
        push_escaped(&mut page.stream, &footer_text);
        page.stream.push_str(") Tj ET\n");
    }
    let page_streams: Vec<&[u8]> = pages.iter().map(|page| page.stream.as_bytes()).collect();
    let compressed_streams = compress_many(&page_streams);
    for (index, _page) in pages.iter().enumerate() {
        let page_id = first_page_id + (index as u32) * 2;
        let content_id = page_id + 1;
        let xobjects = if has_logo {
            format!("/XObject << /Logo {logo_rgb_id} 0 R >>")
        } else {
            String::new()
        };
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {portrait_width} {portrait_height}] /Resources << /Font << /F1 {font_regular_id} 0 R /F2 {font_bold_id} 0 R >> {xobjects} >> /Contents {content_id} 0 R >>").into_bytes());
        let compressed = &compressed_streams[index];
        let mut body = format!("<< /Filter /FlateDecode /Length {} >>\nstream\n", compressed.len()).into_bytes();
        body.extend_from_slice(compressed);
        body.extend_from_slice(b"endstream");
        objects.push(body);
    }
    if let Some((width, height, rgb, alpha)) = logo {
        let rgb_compressed = rgb.to_vec();
        let alpha_compressed = alpha.to_vec();
        let mut rgb_obj = format!(
            "<< /Type /XObject /Subtype /Image /Width {width} /Height {height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /SMask {} 0 R /Length {} >>\nstream\n",
            logo_rgb_id + 1, rgb_compressed.len()
        ).into_bytes();
        rgb_obj.extend_from_slice(&rgb_compressed);
        rgb_obj.extend_from_slice(b"\nendstream");
        objects.push(rgb_obj);
        let mut alpha_obj = format!(
            "<< /Type /XObject /Subtype /Image /Width {width} /Height {height} /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",
            alpha_compressed.len()
        ).into_bytes();
        alpha_obj.extend_from_slice(&alpha_compressed);
        alpha_obj.extend_from_slice(b"\nendstream");
        objects.push(alpha_obj);
    }

    let mut pdf: Vec<u8> = b"%PDF-1.4\n".to_vec();
    let mut offsets: Vec<usize> = Vec::with_capacity(objects.len());
    for (index, object) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        pdf.extend_from_slice(object);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref_offset = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for offset in offsets {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    pdf
}
