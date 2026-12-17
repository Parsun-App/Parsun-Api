use crate::features::inventory::warehouses::reporting::application::dto::response::stock_report_response::StockReportResponse;

pub trait StockPdfPort {
    fn generate_pdf(&self, items: &[StockReportResponse]) -> Vec<u8>;
}
