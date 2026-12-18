use crate::features::sales::invoices::reporting::application::dto::model::sales_report_row::{
    SalesReportRow, TopProductReportRow,
};
use crate::features::sales::invoices::reporting::application::ports::out::sales_report_excel_port::SalesReportExcelPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::xlsx;

pub struct SalesReportExcelGenerator;

impl SalesReportExcelGenerator {
    pub fn new() -> Self {
        Self
    }
}

fn fmt_num(value: &str) -> String {
    messages::number(value)
}

impl SalesReportExcelPort for SalesReportExcelGenerator {
    fn render_sales(&self, rows: &[SalesReportRow]) -> Vec<u8> {
        let headers = [
            messages::text("sales.invoices.reports.customer"),
            messages::text("sales.invoices.reports.invoiceCount"),
            messages::text("sales.invoices.reports.quantitySold"),
            messages::text("sales.invoices.reports.totalLabel"),
        ];
        let data: Vec<Vec<String>> = rows
            .iter()
            .map(|row| {
                vec![
                    row.group_label.clone(),
                    row.invoice_count.clone(),
                    fmt_num(&row.quantity),
                    fmt_num(&row.total),
                ]
            })
            .collect();
        xlsx::render(&headers, &data)
    }

    fn render_top_products(&self, rows: &[TopProductReportRow]) -> Vec<u8> {
        let headers = [
            messages::text("sales.invoices.reports.rank"),
            messages::text("sales.invoices.reports.productLabel"),
            messages::text("sales.invoices.reports.invoiceCount"),
            messages::text("sales.invoices.reports.stock"),
            messages::text("sales.invoices.reports.quantitySold"),
            messages::text("sales.invoices.reports.returnedQuantity"),
            messages::text("sales.invoices.reports.totalLabel"),
            messages::text("sales.invoices.reports.returns"),
            messages::text("sales.invoices.reports.netTotal"),
        ];
        let data: Vec<Vec<String>> = rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                vec![
                    (index + 1).to_string(),
                    match &row.code {
                        Some(code) if !code.trim().is_empty() => format!("{} · {}", code.trim(), row.name),
                        _ => row.name.clone(),
                    },
                    row.invoice_count.clone(),
                    messages::decimal_es(row.stock_quantity.parse::<f64>().unwrap_or(0.0), 2),
                    messages::decimal_es(row.quantity.parse::<f64>().unwrap_or(0.0), 2),
                    messages::decimal_es(row.returned_quantity.parse::<f64>().unwrap_or(0.0), 2),
                    fmt_num(&row.gross_total),
                    fmt_num("0"),
                    fmt_num(&row.gross_total),
                ]
            })
            .collect();
        xlsx::render(&headers, &data)
    }
}
