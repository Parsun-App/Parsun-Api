use crate::features::sales::invoices::reporting::application::dto::model::{
    sales_report_filter::{SalesReportFilter, TopProductsReportFilter},
    sales_report_row::{SalesReportRow, TopProductReportRow},
};
use crate::features::sales::invoices::reporting::application::ports::out::sales_report_pdf_port::SalesReportPdfPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column};

pub struct SalesReportPdfGenerator;

impl SalesReportPdfGenerator {
    pub fn new() -> Self {
        Self
    }
}

fn fmt_num(value: &str) -> String {
    messages::number(value)
}

fn subtitle(date_from: &Option<String>, date_to: &Option<String>, limit: &Option<i64>) -> String {
    let period = if date_from.is_none() {
        messages::text("sales.invoices.reports.allDates").to_owned()
    } else {
        format!(
            "{}{}{}",
            messages::date_dd_mm_yyyy(date_from.as_deref().unwrap_or("")),
            messages::text("sales.invoices.reports.to"),
            messages::date_dd_mm_yyyy(date_to.as_deref().unwrap_or(""))
        )
    };
    let limit_label = match limit {
        Some(value) => value.to_string(),
        None => messages::text("sales.invoices.reports.allProductsLimit").to_owned(),
    };
    format!(
        "{}{}{}{}{}{}",
        messages::text("sales.invoices.reports.generatedOn"),
        messages::datetime_dd_mm_yyyy(&format!("{}", laravel::time::today())),
        messages::text("sales.invoices.reports.period"),
        period,
        messages::text("sales.invoices.reports.limitLabel"),
        limit_label
    )
}

impl SalesReportPdfPort for SalesReportPdfGenerator {
    fn render_sales(&self, rows: &[SalesReportRow], filter: &SalesReportFilter) -> Vec<u8> {
        let columns = vec![
            Column::new(messages::text("sales.invoices.reports.customer"), 4.0, Align::Left),
            Column::new(
                messages::text("sales.invoices.reports.invoiceCount"),
                1.0,
                Align::Center,
            ),
            Column::new(messages::text("sales.invoices.reports.quantitySold"), 1.3, Align::Right),
            Column::new(messages::text("sales.invoices.reports.totalLabel"), 1.6, Align::Right),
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
        let trailing = vec![
            format!(
                "{}{}",
                messages::text("sales.invoices.reports.totalQuantity"),
                fmt_num(&total_quantity.to_string())
            ),
            format!(
                "{}: ${}",
                messages::text("sales.invoices.reports.totalLabel"),
                fmt_num(&total_amount.to_string())
            ),
        ];
        let sub = subtitle(&filter.date_from, &filter.date_to, &filter.limit);
        pdf::render_table(
            messages::text("sales.invoices.reports.salesReport"),
            Some(&sub),
            &columns,
            &data,
            &trailing,
        )
    }

    fn render_top_products(&self, rows: &[TopProductReportRow], filter: &TopProductsReportFilter) -> Vec<u8> {
        let columns = vec![
            Column::new(messages::text("sales.invoices.reports.rank"), 0.6, Align::Center),
            Column::new(messages::text("sales.invoices.reports.productLabel"), 4.0, Align::Left),
            Column::new(
                messages::text("sales.invoices.reports.invoiceCount"),
                0.9,
                Align::Center,
            ),
            Column::new(messages::text("sales.invoices.reports.stock"), 1.0, Align::Right),
            Column::new(messages::text("sales.invoices.reports.quantitySold"), 1.2, Align::Right),
            Column::new(
                messages::text("sales.invoices.reports.returnedQuantity"),
                1.0,
                Align::Right,
            ),
            Column::new(messages::text("sales.invoices.reports.totalLabel"), 1.4, Align::Right),
            Column::new(messages::text("sales.invoices.reports.returns"), 1.3, Align::Right),
            Column::new(messages::text("sales.invoices.reports.netTotal"), 1.5, Align::Right),
        ];
        let mut totals = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
        let data: Vec<Vec<String>> = rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let quantity = row.quantity.parse::<f64>().unwrap_or(0.0);
                let returned = row.returned_quantity.parse::<f64>().unwrap_or(0.0);
                let gross = row.gross_total.parse::<f64>().unwrap_or(0.0);
                let returns = row.returns.parse::<f64>().unwrap_or(0.0);
                let net = gross - returns;
                totals.0 += quantity;
                totals.1 += returned;
                totals.2 += gross;
                totals.3 += returns;
                totals.4 += net;
                let label = match &row.code {
                    Some(code) if !code.trim().is_empty() => format!("{} · {}", code.trim(), row.name),
                    _ => row.name.clone(),
                };
                vec![
                    (index + 1).to_string(),
                    label,
                    row.invoice_count.clone(),
                    messages::decimal_es(row.stock_quantity.parse::<f64>().unwrap_or(0.0), 2),
                    messages::decimal_es(quantity, 2),
                    messages::decimal_es(returned, 2),
                    fmt_num(&row.gross_total),
                    fmt_num(&row.returns),
                    fmt_num(&net.to_string()),
                ]
            })
            .collect();
        let trailing = vec![
            format!(
                "{}{}",
                messages::text("sales.invoices.reports.totalProducts"),
                rows.len()
            ),
            format!(
                "{}{}",
                messages::text("sales.invoices.reports.totalQuantity"),
                fmt_num(&totals.0.to_string())
            ),
            format!(
                "{}{}",
                messages::text("sales.invoices.reports.totalReturnedQuantity"),
                fmt_num(&totals.1.to_string())
            ),
            format!(
                "{}: ${}",
                messages::text("sales.invoices.reports.totalLabel"),
                fmt_num(&totals.2.to_string())
            ),
            format!(
                "{}: ${}",
                messages::text("sales.invoices.reports.returns"),
                fmt_num(&totals.3.to_string())
            ),
            format!(
                "{}: ${}",
                messages::text("sales.invoices.reports.netTotal"),
                fmt_num(&totals.4.to_string())
            ),
        ];
        let sub = subtitle(&filter.date_from, &filter.date_to, &filter.limit);
        pdf::render_table(
            messages::text("sales.invoices.reports.topProductsReport"),
            Some(&sub),
            &columns,
            &data,
            &trailing,
        )
    }
}
