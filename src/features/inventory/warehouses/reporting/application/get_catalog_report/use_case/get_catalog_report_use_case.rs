use crate::features::inventory::warehouses::reporting::application::ReportError;
use crate::features::inventory::warehouses::reporting::application::dto::query::model::catalog_report_query::CatalogReportQuery;
use crate::features::inventory::warehouses::reporting::application::dto::response::catalog_report_response::CatalogReportResponse;
use crate::features::inventory::warehouses::reporting::application::ports::out::catalog_report_repository_port::CatalogReportRepositoryPort;
use crate::shared::dto::PageResponse;

pub struct GetCatalogReportUseCase<R: CatalogReportRepositoryPort> {
    repository: R,
}

impl<R: CatalogReportRepositoryPort> GetCatalogReportUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, query: CatalogReportQuery) -> Result<PageResponse<CatalogReportResponse>, ReportError> {
        self.repository.find_catalog(&query).await
    }
}
