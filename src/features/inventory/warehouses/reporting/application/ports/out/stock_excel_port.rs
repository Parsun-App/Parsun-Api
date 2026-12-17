use crate::features::inventory::warehouses::reporting::application::dto::response::stock_report_response::StockReportResponse;

pub trait StockExcelPort {
    fn generate_excel(&self, items: &[StockReportResponse]) -> Vec<u8>;
}
