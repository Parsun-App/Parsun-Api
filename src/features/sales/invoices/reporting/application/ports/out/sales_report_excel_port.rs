use crate::features::sales::invoices::reporting::application::dto::model::sales_report_row::{
    SalesReportRow, TopProductReportRow,
};

pub trait SalesReportExcelPort {
    fn render_sales(&self, rows: &[SalesReportRow]) -> Vec<u8>;
    fn render_top_products(&self, rows: &[TopProductReportRow]) -> Vec<u8>;
}
