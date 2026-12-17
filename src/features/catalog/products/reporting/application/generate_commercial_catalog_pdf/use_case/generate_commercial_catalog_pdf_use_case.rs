use crate::features::catalog::products::reporting::application::dto::query::model::CommercialCatalogQuery;
use crate::features::catalog::products::reporting::domain::ReportError;

#[allow(async_fn_in_trait)]
pub trait GenerateCommercialCatalogPdfUseCase {
    async fn execute(&self, query: CommercialCatalogQuery) -> Result<Vec<u8>, ReportError>;
}
