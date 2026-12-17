use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::catalog_pdf_query::CatalogPdfQuery;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::catalog_report_query::CatalogReportQuery;
use crate::features::inventory::warehouses::reporting::application::ports::out::catalog_pdf_port::CatalogPdfPort;
use crate::features::inventory::warehouses::reporting::application::ports::out::catalog_report_repository_port::CatalogReportRepositoryPort;

pub struct GenerateCatalogPdfUseCase<R: CatalogReportRepositoryPort, P: CatalogPdfPort> {
    repository: R,
    pdf: P,
}

impl<R: CatalogReportRepositoryPort, P: CatalogPdfPort> GenerateCatalogPdfUseCase<R, P> {
    pub fn new(repository: R, pdf: P) -> Self {
        Self { repository, pdf }
    }

    pub async fn execute(&self, query: CatalogPdfQuery) -> Result<Vec<u8>, ReportError> {
        let report_query = CatalogReportQuery {
            search: query.search,
            category_id: query.category_id,
            warehouse_id: query.warehouse_id,
            composite: query.composite,
            with_stock: query.with_stock,
            low_stock: query.low_stock,
            page: 0,
            size: 10000,
        };
        let page = self.repository.find_catalog(&report_query).await?;
        Ok(self.pdf.generate_pdf(&page.content))
    }
}
