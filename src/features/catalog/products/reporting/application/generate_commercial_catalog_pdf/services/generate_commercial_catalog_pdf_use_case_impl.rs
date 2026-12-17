use crate::features::catalog::products::reporting::application::dto::query::model::CommercialCatalogQuery;
use crate::features::catalog::products::reporting::application::generate_commercial_catalog_pdf::use_case::GenerateCommercialCatalogPdfUseCase;
use crate::features::catalog::products::reporting::application::ports::r#out::commercial_catalog_pdf_port::CommercialCatalogPdfPort;
use crate::features::catalog::products::reporting::application::ports::r#out::commercial_catalog_repository_port::CommercialCatalogRepositoryPort;
use crate::features::catalog::products::reporting::domain::ReportError;

pub struct GenerateCommercialCatalogPdfUseCaseImpl<R: CommercialCatalogRepositoryPort, P: CommercialCatalogPdfPort> {
    repository_port: R,
    pdf_port: P,
}

impl<R: CommercialCatalogRepositoryPort, P: CommercialCatalogPdfPort>
    GenerateCommercialCatalogPdfUseCaseImpl<R, P>
{
    pub fn new(repository_port: R, pdf_port: P) -> Self {
        Self {
            repository_port,
            pdf_port,
        }
    }
}

impl<R: CommercialCatalogRepositoryPort, P: CommercialCatalogPdfPort> GenerateCommercialCatalogPdfUseCase
    for GenerateCommercialCatalogPdfUseCaseImpl<R, P>
{
    async fn execute(&self, query: CommercialCatalogQuery) -> Result<Vec<u8>, ReportError> {
        let items = self.repository_port.find_catalog(&query).await?;
        self.pdf_port.generate_pdf(&items).await
    }
}
