use crate::features::inventory::warehouses::reporting::application::dto::query::model::catalog_pdf_query::CatalogGroupBy;
use crate::features::inventory::warehouses::reporting::application::dto::response::catalog_report_response::CatalogReportResponse;

pub trait CatalogPdfPort {
    fn generate_pdf(&self, items: &[CatalogReportResponse], group_by: CatalogGroupBy) -> Vec<u8>;
}
