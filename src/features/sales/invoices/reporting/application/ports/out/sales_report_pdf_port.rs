use crate::features::sales::invoices::reporting::application::dto::model::{
    sales_report_filter::{SalesReportFilter, TopProductsReportFilter},
    sales_report_row::{SalesReportRow, TopProductReportRow},
};

pub trait SalesReportPdfPort {
    fn render_sales(&self, rows: &[SalesReportRow], filter: &SalesReportFilter) -> Vec<u8>;
    fn render_top_products(&self, rows: &[TopProductReportRow], filter: &TopProductsReportFilter) -> Vec<u8>;
}
