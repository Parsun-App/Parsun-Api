use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::stock_pdf_query::StockPdfQuery;
use crate::features::inventory::warehouses::reporting::application::dto::response::stock_report_response::StockReportResponse;

#[allow(async_fn_in_trait)]
pub trait StockReportRepositoryPort {
    async fn find_all_for_pdf(&self, query: &StockPdfQuery) -> Result<Vec<StockReportResponse>, ReportError>;
}
