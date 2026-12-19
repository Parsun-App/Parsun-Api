use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Workbook};

use crate::features::finance::treasury::reporting::application::dto::model::cash_closing_data::{
    CashClosingReportData, CashClosingRow, CashClosingSection, CashClosingSectionKind,
};
use crate::shared::infrastructure::report::messages;

pub struct CashClosingDetailExcelGenerator;

impl CashClosingDetailExcelGenerator {
    pub fn generate(data: &CashClosingReportData) -> Vec<u8> {
        let method_count = data.columns.len();
        let total_columns = 7 + method_count;
        let last_col = (total_columns - 1) as u16;

        let title_format = Format::new().set_bold().set_font_size(14u8);
        let subtitle_format = Format::new().set_font_size(10u8).set_font_color(Color::RGB(0x555555));
        let section_format = Format::new()
            .set_bold()
            .set_font_size(11u8)
            .set_background_color(Color::RGB(0xE8E8E8));
        let header_format = Format::new()
            .set_bold()
            .set_font_color(Color::White)
            .set_background_color(Color::RGB(0x1F1F1F))
            .set_align(FormatAlign::Center)
            .set_border(FormatBorder::Thin);
        let text_format = Format::new().set_border(FormatBorder::Thin);
        let center_format = Format::new()
            .set_border(FormatBorder::Thin)
            .set_align(FormatAlign::Center);
        let money_format = Format::new()
            .set_border(FormatBorder::Thin)
            .set_num_format("#,##0.00")
            .set_align(FormatAlign::Right);
        let total_text_format = Format::new()
            .set_bold()
            .set_background_color(Color::RGB(0xDDDDDD))
            .set_border(FormatBorder::Thin);
        let total_money_format = Format::new()
            .set_bold()
            .set_background_color(Color::RGB(0xDDDDDD))
            .set_num_format("#,##0.00")
            .set_border(FormatBorder::Thin)
            .set_align(FormatAlign::Right);

        let mut workbook = Workbook::new();
        let worksheet = workbook.add_worksheet();
        let _ = worksheet.set_name("Cierre de Caja Detallado");

        let mut row = 0u32;
        let _ = worksheet.merge_range(
            row,
            0,
            row,
            last_col,
            messages::text("finance.treasury.cash_closing.reports.detailTitle"),
            &title_format,
        );
        row += 1;
        let subtitle = format!(
            "{}{}",
            messages::text("finance.treasury.cash_closing.reports.dateLabel"),
            messages::date_dd_mm_yyyy(&data.date)
        );
        let _ = worksheet.merge_range(row, 0, row, last_col, &subtitle, &subtitle_format);
        row += 2;

        let mut headers = vec![
            messages::text("finance.treasury.cash_closing.reports.issueDate").to_owned(),
            messages::text("finance.treasury.cash_closing.reports.documentType").to_owned(),
            messages::text("finance.treasury.cash_closing.reports.document").to_owned(),
            messages::text("finance.treasury.cash_closing.reports.totalOperation").to_owned(),
        ];
        headers.extend(data.columns.iter().map(|column| column.label.clone()));
        headers.push(messages::text("finance.treasury.cash_closing.reports.balanceApplied").to_owned());
        headers.push(messages::text("finance.treasury.cash_closing.reports.creditNoteApplied").to_owned());
        headers.push(messages::text("finance.treasury.cash_closing.reports.customer").to_owned());

        write_section(
            worksheet,
            &mut row,
            &data.sales,
            &headers,
            last_col,
            method_count,
            &section_format,
            &header_format,
            &text_format,
            &center_format,
            &money_format,
            &total_text_format,
            &total_money_format,
        );
        write_section(
            worksheet,
            &mut row,
            &data.receivables,
            &headers,
            last_col,
            method_count,
            &section_format,
            &header_format,
            &text_format,
            &center_format,
            &money_format,
            &total_text_format,
            &total_money_format,
        );

        let grand_label = messages::text("finance.treasury.cash_closing.reports.grandTotal");
        let _ = worksheet.merge_range(row, 0, row, 2, grand_label, &total_text_format);
        let _ = worksheet.write_number_with_format(row, 3, data.grand_total, &total_money_format);

        let _ = worksheet.set_column_width(0, 13);
        let _ = worksheet.set_column_width(1, 10);
        let _ = worksheet.set_column_width(2, 22);
        let _ = worksheet.set_column_width(3, 16);
        for index in 0..method_count {
            let _ = worksheet.set_column_width((4 + index) as u16, 16);
        }
        let _ = worksheet.set_column_width((4 + method_count) as u16, 18);
        let _ = worksheet.set_column_width((5 + method_count) as u16, 20);
        let _ = worksheet.set_column_width((6 + method_count) as u16, 36);

        workbook.save_to_buffer().unwrap_or_default()
    }
}

#[allow(clippy::too_many_arguments)]
fn write_section(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: &mut u32,
    section: &CashClosingSection,
    headers: &[String],
    last_col: u16,
    method_count: usize,
    section_format: &Format,
    header_format: &Format,
    text_format: &Format,
    center_format: &Format,
    money_format: &Format,
    total_text_format: &Format,
    total_money_format: &Format,
) {
    let title = match section.kind {
        CashClosingSectionKind::Sales => messages::text("finance.treasury.cash_closing.reports.salesSection"),
        CashClosingSectionKind::Receivables => {
            messages::text("finance.treasury.cash_closing.reports.receivablesSection")
        }
    };
    let _ = worksheet.merge_range(*row, 0, *row, last_col, title, section_format);
    *row += 1;
    for (col, header) in headers.iter().enumerate() {
        let _ = worksheet.write_string_with_format(*row, col as u16, header, header_format);
    }
    *row += 1;
    for data_row in &section.rows {
        write_data_row(
            worksheet,
            *row,
            data_row,
            method_count,
            text_format,
            center_format,
            money_format,
        );
        *row += 1;
    }
    write_total_row(
        worksheet,
        *row,
        section,
        method_count,
        total_text_format,
        total_money_format,
    );
    *row += 1;
    *row += 1;
}

fn write_data_row(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    data_row: &CashClosingRow,
    method_count: usize,
    text_format: &Format,
    center_format: &Format,
    money_format: &Format,
) {
    let _ = worksheet.write_string_with_format(row, 0, messages::date_dd_mm_yyyy(&data_row.date), center_format);
    let _ = worksheet.write_string_with_format(row, 1, &data_row.document_type, center_format);
    let _ = worksheet.write_string_with_format(row, 2, &data_row.document_number, text_format);
    let _ = worksheet.write_number_with_format(row, 3, data_row.total_operation, money_format);
    for index in 0..method_count {
        let amount = data_row.method_amounts.get(index).copied().unwrap_or(0.0);
        let _ = worksheet.write_number_with_format(row, (4 + index) as u16, amount, money_format);
    }
    let _ = worksheet.write_number_with_format(row, (4 + method_count) as u16, data_row.balance_applied, money_format);
    let _ = worksheet.write_number_with_format(
        row,
        (5 + method_count) as u16,
        data_row.credit_note_applied,
        money_format,
    );
    let _ = worksheet.write_string_with_format(row, (6 + method_count) as u16, &data_row.customer_name, text_format);
}

fn write_total_row(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    section: &CashClosingSection,
    method_count: usize,
    total_text_format: &Format,
    total_money_format: &Format,
) {
    let _ = worksheet.write_string_with_format(
        row,
        2,
        messages::text("finance.treasury.cash_closing.reports.total"),
        total_text_format,
    );
    let _ = worksheet.write_number_with_format(row, 3, section.total_operation, total_money_format);
    for index in 0..method_count {
        let amount = section.method_totals.get(index).copied().unwrap_or(0.0);
        let _ = worksheet.write_number_with_format(row, (4 + index) as u16, amount, total_money_format);
    }
    let _ = worksheet.write_number_with_format(
        row,
        (4 + method_count) as u16,
        section.total_balance_applied,
        total_money_format,
    );
    let _ = worksheet.write_number_with_format(
        row,
        (5 + method_count) as u16,
        section.total_credit_note_applied,
        total_money_format,
    );
}
