use crate::features::inventory::warehouses::reporting::application::dto::response::catalog_report_response::CatalogReportResponse;

pub trait CatalogPdfPort {
    fn generate_pdf(&self, items: &[CatalogReportResponse]) -> Vec<u8>;
}
