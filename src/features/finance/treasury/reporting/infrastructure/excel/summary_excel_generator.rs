use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Workbook};

use crate::features::finance::treasury::reporting::application::dto::model::cash_closing_data::CashClosingReportData;
use crate::shared::infrastructure::report::messages;

pub struct CashClosingSummaryExcelGenerator;

impl CashClosingSummaryExcelGenerator {
    pub fn generate(data: &CashClosingReportData) -> Vec<u8> {
        let summary = &data.summary;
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
        let money_format = Format::new()
            .set_border(FormatBorder::Thin)
            .set_num_format("#,##0.00")
            .set_align(FormatAlign::Right);
        let integer_format = Format::new()
            .set_border(FormatBorder::Thin)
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
        let _ = worksheet.set_name("Cierre de Caja Resumen");

        let mut row = 0u32;
        let _ = worksheet.merge_range(
            row,
            0,
            row,
            1,
            messages::text("finance.treasury.cash_closing.reports.summaryTitle"),
            &title_format,
        );
        row += 1;
        let subtitle = format!(
            "{}{}",
            messages::text("finance.treasury.cash_closing.reports.dateLabel"),
            messages::date_dd_mm_yyyy(&data.date)
        );
        let _ = worksheet.merge_range(row, 0, row, 1, &subtitle, &subtitle_format);
        row += 2;

        let _ = worksheet.merge_range(
            row,
            0,
            row,
            1,
            messages::text("finance.treasury.cash_closing.reports.summarySection"),
            &section_format,
        );
        row += 1;
        let _ = worksheet.write_string_with_format(
            row,
            0,
            messages::text("finance.treasury.cash_closing.reports.concept"),
            &header_format,
        );
        let _ = worksheet.write_string_with_format(
            row,
            1,
            messages::text("finance.treasury.cash_closing.reports.total"),
            &header_format,
        );
        row += 1;
        let metrics = vec![
            ("totalInvoices", summary.total_invoices),
            ("totalReturns", summary.total_returns),
            ("totalSales", summary.total_sales),
            ("incomeSales", summary.total_income_sales),
            ("incomeCollections", summary.total_income_collections),
            ("totalIncome", summary.total_income),
            ("balanceAppliedSales", summary.total_balance_applied_sales),
            ("balanceAppliedCollections", summary.total_balance_applied_collections),
            ("totalBalanceApplied", summary.total_balance_applied),
            ("creditNotesApplied", summary.total_credit_notes),
            ("thirdParty", summary.total_third_party),
            ("incomeNetThirdParty", summary.total_income_net_third_party),
        ];
        for (key, value) in metrics {
            let label = messages::text(&format!("finance.treasury.cash_closing.reports.{key}"));
            let _ = worksheet.write_string_with_format(row, 0, label, &text_format);
            let _ = worksheet.write_number_with_format(row, 1, value, &money_format);
            row += 1;
        }
        let _ = worksheet.write_string_with_format(
            row,
            0,
            messages::text("finance.treasury.cash_closing.reports.creditBalance"),
            &total_text_format,
        );
        let _ = worksheet.write_number_with_format(row, 1, summary.total_credit_balance, &total_money_format);
        row += 2;

        let _ = worksheet.merge_range(
            row,
            0,
            row,
            1,
            messages::text("finance.treasury.cash_closing.reports.cashForms"),
            &section_format,
        );
        row += 1;
        let _ = worksheet.write_string_with_format(
            row,
            0,
            messages::text("finance.treasury.cash_closing.reports.paymentMethod"),
            &header_format,
        );
        let _ = worksheet.write_string_with_format(
            row,
            1,
            messages::text("finance.treasury.cash_closing.reports.total"),
            &header_format,
        );
        row += 1;
        for (index, column) in data.columns.iter().enumerate() {
            let amount = summary.method_totals.get(index).copied().unwrap_or(0.0);
            let _ = worksheet.write_string_with_format(row, 0, &column.label, &text_format);
            let _ = worksheet.write_number_with_format(row, 1, amount, &money_format);
            row += 1;
        }
        let _ = worksheet.write_string_with_format(
            row,
            0,
            messages::text("finance.treasury.cash_closing.reports.totalInDollars"),
            &total_text_format,
        );
        let _ = worksheet.write_number_with_format(row, 1, summary.total_in_dollars, &total_money_format);
        row += 2;

        let _ = worksheet.merge_range(
            row,
            0,
            row,
            1,
            messages::text("finance.treasury.cash_closing.reports.counts"),
            &section_format,
        );
        row += 1;
        let _ = worksheet.write_string_with_format(
            row,
            0,
            messages::text("finance.treasury.cash_closing.reports.concept"),
            &header_format,
        );
        let _ = worksheet.write_string_with_format(
            row,
            1,
            messages::text("finance.treasury.cash_closing.reports.total"),
            &header_format,
        );
        row += 1;
        let counts = vec![
            ("invoiceCount", summary.invoice_count),
            ("returnCount", summary.return_count),
            ("paymentCount", summary.payment_count),
            ("advanceCount", summary.advance_count),
            ("creditNoteCount", summary.credit_note_count),
        ];
        for (key, value) in counts {
            let label = messages::text(&format!("finance.treasury.cash_closing.reports.{key}"));
            let _ = worksheet.write_string_with_format(row, 0, label, &text_format);
            let _ = worksheet.write_number_with_format(row, 1, value as f64, &integer_format);
            row += 1;
        }

        let _ = worksheet.set_column_width(0, 48);
        let _ = worksheet.set_column_width(1, 18);

        workbook.save_to_buffer().unwrap_or_default()
    }
}
