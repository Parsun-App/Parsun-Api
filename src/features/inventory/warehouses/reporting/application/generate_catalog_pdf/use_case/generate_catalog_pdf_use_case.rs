use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::catalog_pdf_query::CatalogPdfQuery;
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
        let group_by = query.group_by;
        let items = self.repository.find_all_for_excel(&query).await?;
        Ok(self.pdf.generate_pdf(&items, group_by))
    }
}
