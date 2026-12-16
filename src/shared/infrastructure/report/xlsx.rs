use rust_xlsxwriter::{Format, Workbook};

pub fn render(headers: &[&str], rows: &[Vec<String>]) -> Vec<u8> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    let _ = worksheet.set_name("Reporte");
    let bold = Format::new().set_bold();
    for (col, header) in headers.iter().enumerate() {
        let _ = worksheet.write_string_with_format(0, col as u16, *header, &bold);
    }
    for (row_index, row) in rows.iter().enumerate() {
        for (col, value) in row.iter().enumerate() {
            let _ = worksheet.write_string((row_index + 1) as u32, col as u16, value);
        }
    }
    workbook.save_to_buffer().unwrap_or_default()
}
