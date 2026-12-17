use crate::features::inventory::warehouses::reporting::application::dto::query::model::stock_pdf_query::StockGroupBy;
use crate::features::inventory::warehouses::reporting::application::dto::response::stock_report_response::StockReportResponse;

pub trait StockExcelPort {
    fn generate_excel(&self, items: &[StockReportResponse], group_by: StockGroupBy) -> Vec<u8>;
}
