use std::fmt::Write as _;

use crate::features::catalog::products::reporting::application::dto::response::CommercialCatalogResponse;
use crate::features::catalog::products::reporting::application::ports::r#out::commercial_catalog_pdf_port::CommercialCatalogPdfPort;
use crate::features::catalog::products::reporting::application::ports::r#out::media_gateway::MediaGateway;
use crate::features::catalog::products::reporting::domain::ReportError;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf;

const PAGE_WIDTH: f32 = 595.0;
const PAGE_HEIGHT: f32 = 842.0;
const MARGIN: f32 = 40.0;
const CONTENT_START_GAP: f32 = 120.0;
const CONTENT_TOP_GAP: f32 = 10.0;
const IMAGE_SIZE: f32 = 120.0;
const CARD_HEIGHT: f32 = 140.0;
const CARD_GAP: f32 = 8.0;
const CATEGORY_HEIGHT: f32 = 24.0;
const CATEGORY_GAP: f32 = 8.0;
const BOTTOM_LIMIT: f32 = 40.0;

const BORDER_COLOR: (f32, f32, f32) = (210.0, 210.0, 210.0);
const CATEGORY_BG: (f32, f32, f32) = (240.0, 240.0, 240.0);
const PLACEHOLDER_BG: (f32, f32, f32) = (230.0, 230.0, 230.0);
const PRICE_COLOR: (f32, f32, f32) = (30.0, 30.0, 30.0);
const DARK_GRAY: (f32, f32, f32) = (64.0, 64.0, 64.0);
const GRAY: (f32, f32, f32) = (128.0, 128.0, 128.0);
const BLACK: (f32, f32, f32) = (0.0, 0.0, 0.0);

enum CatalogImage {
    Png {
        width: u32,
        height: u32,
        rgb: Vec<u8>,
        alpha: Vec<u8>,
    },
    Jpeg {
        width: u32,
        height: u32,
        data: Vec<u8>,
    },
}

impl CatalogImage {
    fn dimensions(&self) -> (u32, u32) {
        match self {
            Self::Png { width, height, .. } => (*width, *height),
            Self::Jpeg { width, height, .. } => (*width, *height),
        }
    }
}

struct Content {
    stream: String,
    images: Vec<String>,
}

impl Content {
    fn new() -> Self {
        Self {
            stream: String::with_capacity(4096),
            images: Vec::new(),
        }
    }

    fn with_capacity(capacity: usize) -> Self {
        Self {
            stream: String::with_capacity(capacity),
            images: Vec::new(),
        }
    }

    fn rect_fill(&mut self, x: f32, y: f32, w: f32, h: f32, rgb: (f32, f32, f32)) {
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

    fn rect_stroke(&mut self, x: f32, y: f32, w: f32, h: f32, rgb: (f32, f32, f32)) {
        let _ = writeln!(
            self.stream,
            "{:.3} {:.3} {:.3} RG 0.5 w {:.2} {:.2} {:.2} {:.2} re S",
            rgb.0 / 255.0,
            rgb.1 / 255.0,
            rgb.2 / 255.0,
            x,
            y,
            w,
            h
        );
    }

    fn text(&mut self, value: &str, x: f32, y: f32, size: f32, bold: bool, rgb: (f32, f32, f32), max_width: f32) {
        let font = if bold { "/F2" } else { "/F1" };
        let text = truncate(value, size, bold, max_width);
        let escaped = pdf::escape(&text);
        let _ = writeln!(
            self.stream,
            "BT {font} {:.2} Tf {:.3} {:.3} {:.3} rg {:.2} {:.2} Td ({}) Tj ET",
            size,
            rgb.0 / 255.0,
            rgb.1 / 255.0,
            rgb.2 / 255.0,
            x,
            y,
            escaped
        );
    }

    fn centered_text(
        &mut self,
        value: &str,
        center_x: f32,
        y: f32,
        size: f32,
        bold: bool,
        rgb: (f32, f32, f32),
        max_width: f32,
    ) {
        let text = truncate(value, size, bold, max_width);
        let width = pdf::text_width(&text, size, bold);
        let x = center_x - width / 2.0;
        let font = if bold { "/F2" } else { "/F1" };
        let escaped = pdf::escape(&text);
        let _ = writeln!(
            self.stream,
            "BT {font} {:.2} Tf {:.3} {:.3} {:.3} rg {:.2} {:.2} Td ({}) Tj ET",
            size,
            rgb.0 / 255.0,
            rgb.1 / 255.0,
            rgb.2 / 255.0,
            x,
            y,
            escaped
        );
    }

    fn image(&mut self, name: &str, x: f32, y: f32, w: f32, h: f32) {
        if !self.images.iter().any(|entry| entry == name) {
            self.images.push(name.to_owned());
        }
        let _ = writeln!(self.stream, "q {:.2} 0 0 {:.2} {:.2} {:.2} cm /{name} Do Q", w, h, x, y);
    }
}

fn truncate(value: &str, size: f32, bold: bool, max_width: f32) -> String {
    let value: String = value.chars().filter(|ch| !ch.is_control()).collect();
    if pdf::text_width(&value, size, bold) <= max_width {
        return value;
    }
    let ellipsis = "...";
    let mut result = String::new();
    let limit = max_width - pdf::text_width(ellipsis, size, bold);
    for ch in value.chars() {
        let candidate = format!("{result}{ch}");
        if pdf::text_width(&candidate, size, bold) > limit {
            break;
        }
        result.push(ch);
    }
    result.push_str(ellipsis);
    result
}

fn draw_wrapped(content: &mut Content, text: &str, x: f32, y: f32, max_width: f32, max_lines: usize) {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return;
    }
    let mut current = String::new();
    let mut line = 0usize;
    let mut cursor_y = y;
    for (index, word) in words.iter().enumerate() {
        let candidate = if current.is_empty() {
            (*word).to_owned()
        } else {
            format!("{current} {word}")
        };
        if pdf::text_width(&candidate, 10.0, false) > max_width && !current.is_empty() {
            let last = line == max_lines - 1 || index == words.len() - 1;
            let display = if last { format!("{current}...") } else { current.clone() };
            content.text(&display, x, cursor_y, 10.0, false, DARK_GRAY, max_width);
            if last {
                return;
            }
            current = (*word).to_owned();
            cursor_y -= 13.0;
            line += 1;
        } else {
            current = candidate;
        }
    }
    if line < max_lines && !current.is_empty() {
        content.text(&current, x, cursor_y, 10.0, false, DARK_GRAY, max_width);
    }
}

fn jpeg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return None;
    }
    let mut index = 2usize;
    while index + 3 < bytes.len() {
        if bytes[index] != 0xFF {
            index += 1;
            continue;
        }
        let marker = bytes[index + 1];
        index += 2;
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        if marker == 0x01 || (0xD0..=0xD8).contains(&marker) {
            continue;
        }
        if index + 2 > bytes.len() {
            break;
        }
        let length = u16::from_be_bytes([bytes[index], bytes[index + 1]]) as usize;
        if (0xC0..=0xC3).contains(&marker)
            || (0xC5..=0xC7).contains(&marker)
            || (0xC9..=0xCB).contains(&marker)
            || (0xCD..=0xCF).contains(&marker)
        {
            if index + 7 <= bytes.len() {
                let height = u16::from_be_bytes([bytes[index + 3], bytes[index + 4]]) as u32;
                let width = u16::from_be_bytes([bytes[index + 5], bytes[index + 6]]) as u32;
                return Some((width, height));
            }
            return None;
        }
        index += length;
    }
    None
}

fn decode_image(bytes: &[u8]) -> Option<CatalogImage> {
    if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
        let (width, height) = jpeg_dimensions(bytes)?;
        return Some(CatalogImage::Jpeg {
            width,
            height,
            data: bytes.to_vec(),
        });
    }
    if let Some((width, height, rgb, alpha)) = pdf::decode_png(bytes) {
        return Some(CatalogImage::Png {
            width,
            height,
            rgb: pdf::compress(&rgb),
            alpha: pdf::compress(&alpha),
        });
    }
    decode_with_image_crate(bytes)
}

fn decode_with_image_crate(bytes: &[u8]) -> Option<CatalogImage> {
    let image = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = image.dimensions();
    let mut rgb = Vec::with_capacity((width * height * 3) as usize);
    let mut alpha = Vec::with_capacity((width * height) as usize);
    for pixel in image.pixels() {
        rgb.extend_from_slice(&pixel.0[0..3]);
        alpha.push(pixel.0[3]);
    }
    Some(CatalogImage::Png {
        width,
        height,
        rgb: pdf::compress(&rgb),
        alpha: pdf::compress(&alpha),
    })
}

struct CardLabels {
    no_image: &'static str,
    sku: &'static str,
    price: &'static str,
    price_label: &'static str,
    stock: &'static str,
}

fn render_card(item: &CommercialCatalogResponse, image: Option<(&str, (u32, u32))>, labels: &CardLabels) -> Content {
    let mut content = Content::with_capacity(512);
    let content_width = PAGE_WIDTH - 2.0 * MARGIN;
    let top = 0.0f32;
    let bottom = top - CARD_HEIGHT;
    content.rect_stroke(MARGIN, bottom, content_width, CARD_HEIGHT, BORDER_COLOR);

    let image_x = MARGIN + 10.0;
    let image_y = bottom + 10.0;
    if let Some((name, (width, height))) = image {
        let scale = (IMAGE_SIZE / width.max(1) as f32).min(IMAGE_SIZE / height.max(1) as f32);
        let draw_w = width as f32 * scale;
        let draw_h = height as f32 * scale;
        let draw_x = image_x + (IMAGE_SIZE - draw_w) / 2.0;
        let draw_y = image_y + (IMAGE_SIZE - draw_h) / 2.0;
        content.image(name, draw_x, draw_y, draw_w, draw_h);
    } else {
        content.rect_fill(image_x, image_y, IMAGE_SIZE, IMAGE_SIZE, PLACEHOLDER_BG);
        content.centered_text(
            labels.no_image,
            image_x + IMAGE_SIZE / 2.0,
            image_y + IMAGE_SIZE / 2.0,
            9.0,
            false,
            GRAY,
            IMAGE_SIZE - 10.0,
        );
    }

    let info_x = image_x + IMAGE_SIZE + 12.0;
    let info_width = MARGIN + content_width - 10.0 - info_x;
    content.text(&item.product_name, info_x, top - 24.0, 13.0, true, BLACK, info_width);
    let sku_label = format!("{}{}", labels.sku, item.sku);
    content.text(&sku_label, info_x, top - 41.0, 9.0, false, DARK_GRAY, info_width);

    if let Some(description) = item.description.as_ref().filter(|value| !value.trim().is_empty()) {
        draw_wrapped(&mut content, description, info_x, top - 58.0, info_width, 2);
    }

    if let Some(price) = item.price.as_ref() {
        let formatted = messages::decimal_es_str(&price.to_string(), 2);
        content.text(
            &format!("$ {formatted}"),
            info_x,
            top - 96.0,
            14.0,
            true,
            PRICE_COLOR,
            info_width,
        );
        let price_type_label = match item.price_type_name.as_ref() {
            Some(name) => format!("{}{}", labels.price, name),
            None => labels.price_label.to_owned(),
        };
        content.text(&price_type_label, info_x, top - 111.0, 8.0, false, GRAY, info_width);
    }
    if let Some(stock) = item.stock {
        let stock_label = format!("{} {}", labels.stock, messages::decimal_es(stock, 2));
        content.text(&stock_label, info_x, top - 126.0, 9.0, false, DARK_GRAY, info_width);
    }
    content
}

fn render_cards_parallel(
    items: &[&CommercialCatalogResponse],
    images: &[Option<(String, (u32, u32))>],
    labels: &CardLabels,
) -> Vec<String> {
    let render = |index: usize| {
        let image = images[index]
            .as_ref()
            .map(|(name, dimensions)| (name.as_str(), *dimensions));
        render_card(items[index], image, labels).stream
    };
    let len = items.len();
    let workers = std::thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(1)
        .min(len.max(1));
    if len < 16 || workers <= 1 {
        return (0..len).map(render).collect();
    }
    let indices: Vec<usize> = (0..len).collect();
    let chunk_size = len.div_ceil(workers);
    let parallel = std::thread::scope(|scope| {
        let handles: Vec<_> = indices
            .chunks(chunk_size)
            .map(|chunk| scope.spawn(move || chunk.iter().map(|&index| render(index)).collect::<Vec<_>>()))
            .collect();
        let mut output = Vec::with_capacity(len);
        for handle in handles {
            match handle.join() {
                Ok(chunk) => output.extend(chunk),
                Err(_) => return None,
            }
        }
        Some(output)
    });
    parallel.unwrap_or_else(|| (0..len).map(render).collect())
}

struct CatalogPdf {
    pages: Vec<Content>,
    images: Vec<(String, CatalogImage)>,
    y: f32,
}

impl CatalogPdf {
    fn new() -> Self {
        Self {
            pages: vec![Content::new()],
            images: Vec::new(),
            y: PAGE_HEIGHT - MARGIN - CONTENT_START_GAP,
        }
    }

    fn current(&mut self) -> &mut Content {
        self.pages.last_mut().expect("catalog always has a page")
    }

    fn ensure(&mut self, needed: f32) {
        if self.y - needed < BOTTOM_LIMIT {
            self.pages.push(Content::new());
            self.y = PAGE_HEIGHT - MARGIN - CONTENT_TOP_GAP;
        }
    }

    fn draw_logo(&mut self) {
        let Some((image_width, image_height, rgb, alpha)) = pdf::compressed_logo() else {
            return;
        };
        let name = "Logo".to_owned();
        self.images.push((
            name.clone(),
            CatalogImage::Png {
                width: *image_width,
                height: *image_height,
                rgb: rgb.clone(),
                alpha: alpha.clone(),
            },
        ));
        let height = 45.0f32;
        let width = (*image_width as f32 * height / (*image_height).max(1) as f32).min(125.0);
        let top = PAGE_HEIGHT - MARGIN;
        self.y = top - CONTENT_START_GAP;
        let y = top - height;
        self.current().image(&name, MARGIN, y, width, height);
    }

    fn place_card(&mut self, card: &str, image_name: Option<&str>) {
        let top = self.y;
        if let Some(name) = image_name {
            let page = self.current();
            if !page.images.iter().any(|entry| entry == name) {
                page.images.push(name.to_owned());
            }
        }
        let page = self.current();
        let _ = writeln!(page.stream, "q 1 0 0 1 0 {top:.2} cm");
        page.stream.push_str(card);
        page.stream.push_str("Q\n");
        self.y -= CARD_HEIGHT + CARD_GAP;
    }

    fn finish(mut self) -> Vec<u8> {
        let total = self.pages.len();
        for (index, page) in self.pages.iter_mut().enumerate() {
            let footer = format!(
                "{}{}{}{}",
                messages::text("catalog.products.reports.page"),
                index + 1,
                messages::text("catalog.products.reports.of"),
                total
            );
            page.centered_text(
                &footer,
                PAGE_WIDTH / 2.0,
                24.0,
                8.0,
                false,
                GRAY,
                PAGE_WIDTH - 2.0 * MARGIN,
            );
        }

        let page_count = self.pages.len();
        let image_base_id = 5 + (page_count as u32) * 2;
        let font_regular_id = 3u32;
        let font_bold_id = 4u32;

        let mut objects: Vec<Vec<u8>> = Vec::new();
        objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
        let kids = (0..page_count)
            .map(|index| format!("{} 0 R", 5 + (index as u32) * 2))
            .collect::<Vec<_>>()
            .join(" ");
        objects.push(format!("<< /Type /Pages /Kids [{kids}] /Count {page_count} >>").into_bytes());
        objects.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec());
        objects
            .push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".to_vec());

        let mut image_ids: Vec<(String, u32)> = Vec::with_capacity(self.images.len());
        let mut next_image_id = image_base_id;
        for (name, image) in &self.images {
            image_ids.push((name.clone(), next_image_id));
            next_image_id += match image {
                CatalogImage::Png { .. } => 2,
                CatalogImage::Jpeg { .. } => 1,
            };
        }

        let page_streams: Vec<&[u8]> = self.pages.iter().map(|page| page.stream.as_bytes()).collect();
        let compressed_streams = pdf::compress_many(&page_streams);

        for (index, page) in self.pages.iter().enumerate() {
            let page_id = 5 + (index as u32) * 2;
            let content_id = page_id + 1;
            let mut xobjects = String::new();
            for name in &page.images {
                if let Some((_, id)) = image_ids.iter().find(|(entry, _)| entry == name) {
                    xobjects.push_str(&format!("/{name} {id} 0 R "));
                }
            }
            let xobject_entry = if xobjects.is_empty() {
                String::new()
            } else {
                format!("/XObject << {xobjects}>> ")
            };
            objects.push(
                format!(
                    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_WIDTH} {PAGE_HEIGHT}] /Resources << /Font << /F1 {font_regular_id} 0 R /F2 {font_bold_id} 0 R >> {}>> /Contents {content_id} 0 R >>",
                    xobject_entry
                )
                .into_bytes(),
            );
            let stream = &compressed_streams[index];
            let mut body = format!("<< /Filter /FlateDecode /Length {} >>\nstream\n", stream.len()).into_bytes();
            body.extend_from_slice(stream);
            body.extend_from_slice(b"endstream");
            objects.push(body);
        }

        for (_, image) in self.images {
            match image {
                CatalogImage::Png {
                    width,
                    height,
                    rgb,
                    alpha,
                } => {
                    let rgb_compressed = rgb;
                    let alpha_compressed = alpha;
                    let current_id = objects.len() as u32 + 1;
                    objects.push(
                        format!(
                            "<< /Type /XObject /Subtype /Image /Width {width} /Height {height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /SMask {} 0 R /Length {} >>\nstream\n",
                            current_id + 1,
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
                CatalogImage::Jpeg { width, height, data } => {
                    objects.push(
                        format!(
                            "<< /Type /XObject /Subtype /Image /Width {width} /Height {height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
                            data.len()
                        )
                        .into_bytes()
                        .into_iter()
                        .chain(data)
                        .chain(b"\nendstream".iter().copied())
                        .collect(),
                    );
                }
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
}

pub struct CommercialCatalogPdfGenerator<M: MediaGateway> {
    media: M,
}

impl<M: MediaGateway> CommercialCatalogPdfGenerator<M> {
    pub fn new(media: M) -> Self {
        Self { media }
    }
}

impl<M: MediaGateway> CommercialCatalogPdfPort for CommercialCatalogPdfGenerator<M> {
    async fn generate_pdf(&self, items: &[CommercialCatalogResponse]) -> Result<Vec<u8>, ReportError> {
        let content_width = PAGE_WIDTH - 2.0 * MARGIN;
        let mut builder = CatalogPdf::new();
        builder.draw_logo();
        builder.current().text(
            messages::text("catalog.products.reports.commercialCatalog"),
            MARGIN,
            PAGE_HEIGHT - MARGIN - 70.0,
            20.0,
            true,
            BLACK,
            content_width,
        );
        let subtitle = format!(
            "{}{}",
            messages::text("catalog.products.reports.generatedOn"),
            messages::today_dd_mm_yyyy()
        );
        builder.current().text(
            &subtitle,
            MARGIN,
            PAGE_HEIGHT - MARGIN - 88.0,
            10.0,
            false,
            DARK_GRAY,
            content_width,
        );

        let mut grouped: Vec<(String, Vec<&CommercialCatalogResponse>)> = Vec::new();
        for item in items {
            let category = if item.category_name.trim().is_empty() {
                "-".to_owned()
            } else {
                item.category_name.clone()
            };
            match grouped.iter_mut().find(|(name, _)| name == &category) {
                Some((_, group)) => group.push(item),
                None => grouped.push((category, vec![item])),
            }
        }

        let mut card_items: Vec<&CommercialCatalogResponse> = Vec::new();
        let mut card_images_loaded: Vec<Option<CatalogImage>> = Vec::new();
        let mut group_ranges: Vec<(String, std::ops::Range<usize>)> = Vec::with_capacity(grouped.len());
        for (category, group) in grouped {
            let start = card_items.len();
            for item in group {
                let image = match item.photo.as_ref().filter(|value| !value.is_empty()) {
                    Some(photo) => self.media.load(photo).await.ok().and_then(|bytes| decode_image(&bytes)),
                    None => None,
                };
                card_items.push(item);
                card_images_loaded.push(image);
            }
            let end = card_items.len();
            group_ranges.push((category, start..end));
        }

        let mut card_images: Vec<Option<(String, (u32, u32))>> = Vec::with_capacity(card_items.len());
        for image in card_images_loaded {
            if let Some(image) = image {
                let dimensions = image.dimensions();
                let name = format!("Img{}", builder.images.len() + 1);
                card_images.push(Some((name.clone(), dimensions)));
                builder.images.push((name, image));
            } else {
                card_images.push(None);
            }
        }

        let labels = CardLabels {
            no_image: messages::text("catalog.products.reports.noImage"),
            sku: messages::text("catalog.products.reports.sku"),
            price: messages::text("catalog.products.reports.price"),
            price_label: messages::text("catalog.products.reports.priceLabel"),
            stock: messages::text("catalog.products.reports.stock"),
        };
        let card_streams = render_cards_parallel(&card_items, &card_images, &labels);

        for (category, range) in group_ranges {
            builder.ensure(CATEGORY_HEIGHT + CATEGORY_GAP);
            let header_y = builder.y;
            builder.current().rect_fill(
                MARGIN,
                header_y - CATEGORY_HEIGHT,
                content_width,
                CATEGORY_HEIGHT,
                CATEGORY_BG,
            );
            builder.current().text(
                &category,
                MARGIN + 8.0,
                header_y - 16.0,
                13.0,
                true,
                DARK_GRAY,
                content_width - 16.0,
            );
            builder.y -= CATEGORY_HEIGHT + CATEGORY_GAP;

            for index in range {
                builder.ensure(CARD_HEIGHT + CARD_GAP);
                let image_name = card_images[index].as_ref().map(|(name, _)| name.as_str());
                builder.place_card(&card_streams[index], image_name);
            }
        }

        Ok(builder.finish())
    }
}
