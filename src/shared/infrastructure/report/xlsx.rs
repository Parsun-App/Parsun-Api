use rust_xlsxwriter::{Format, FormatAlign, Workbook};

pub fn render(headers: &[&str], rows: &[Vec<String>]) -> Vec<u8> {
    render_aligned(headers, rows, &[])
}

pub fn render_aligned(headers: &[&str], rows: &[Vec<String>], alignments: &[FormatAlign]) -> Vec<u8> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    let _ = worksheet.set_name("Reporte");
    let header_formats: Vec<Format> = (0..headers.len())
        .map(|index| {
            let format = Format::new().set_bold();
            match alignments.get(index) {
                Some(align) => format.set_align(*align),
                None => format,
            }
        })
        .collect();
    let cell_formats: Vec<Option<Format>> = (0..headers.len())
        .map(|index| alignments.get(index).map(|align| Format::new().set_align(*align)))
        .collect();
    for (col, header) in headers.iter().enumerate() {
        let _ = worksheet.write_string_with_format(0, col as u16, *header, &header_formats[col]);
    }
    for (row_index, row) in rows.iter().enumerate() {
        for (col, value) in row.iter().enumerate() {
            if let Some(Some(format)) = cell_formats.get(col) {
                let _ = worksheet.write_string_with_format((row_index + 1) as u32, col as u16, value, format);
            } else {
                let _ = worksheet.write_string((row_index + 1) as u32, col as u16, value);
            }
        }
    }
    workbook.save_to_buffer().unwrap_or_default()
}
