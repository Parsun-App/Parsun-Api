use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::catalog_pdf_query::CatalogPdfQuery;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::catalog_report_query::CatalogReportQuery;
use crate::features::inventory::warehouses::reporting::application::dto::response::catalog_report_response::CatalogReportResponse;
use crate::shared::dto::PageResponse;

#[allow(async_fn_in_trait)]
pub trait CatalogReportRepositoryPort {
    async fn find_catalog(&self, query: &CatalogReportQuery) -> Result<PageResponse<CatalogReportResponse>, ReportError>;
    async fn find_all_for_excel(&self, query: &CatalogPdfQuery) -> Result<Vec<CatalogReportResponse>, ReportError>;
}
