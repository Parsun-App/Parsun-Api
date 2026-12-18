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
        let mut total_quantity = 0.0f64;
        let mut total_amount = 0.0f64;
        let data: Vec<Vec<String>> = rows
            .iter()
            .map(|row| {
                total_quantity += row.quantity.parse::<f64>().unwrap_or(0.0);
                total_amount += row.total.parse::<f64>().unwrap_or(0.0);
                vec![
                    row.group_label.clone(),
                    row.invoice_count.clone(),
                    fmt_num(&row.quantity),
                    fmt_num(&row.total),
                ]
            })
            .collect();
        let totals = vec![
            messages::text("sales.invoices.reports.totalLabel").to_owned(),
            rows.len().to_string(),
            fmt_num(&total_quantity.to_string()),
            fmt_num(&total_amount.to_string()),
        ];
        xlsx::render_with_totals(&headers, &data, &totals)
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
        let mut total_quantity = 0.0f64;
        let mut total_returned = 0.0f64;
        let mut total_gross = 0.0f64;
        let mut total_returns = 0.0f64;
        let mut total_net = 0.0f64;
        let data: Vec<Vec<String>> = rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let gross = row.gross_total.parse::<f64>().unwrap_or(0.0);
                let returns = row.returns.parse::<f64>().unwrap_or(0.0);
                let net = gross - returns;
                total_quantity += row.quantity.parse::<f64>().unwrap_or(0.0);
                total_returned += row.returned_quantity.parse::<f64>().unwrap_or(0.0);
                total_gross += gross;
                total_returns += returns;
                total_net += net;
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
                    fmt_num(&row.returns),
                    fmt_num(&net.to_string()),
                ]
            })
            .collect();
        let totals = vec![
            String::new(),
            messages::text("sales.invoices.reports.totalLabel").to_owned(),
            rows.len().to_string(),
            String::new(),
            fmt_num(&total_quantity.to_string()),
            fmt_num(&total_returned.to_string()),
            fmt_num(&total_gross.to_string()),
            fmt_num(&total_returns.to_string()),
            fmt_num(&total_net.to_string()),
        ];
        xlsx::render_with_totals(&headers, &data, &totals)
    }
}
