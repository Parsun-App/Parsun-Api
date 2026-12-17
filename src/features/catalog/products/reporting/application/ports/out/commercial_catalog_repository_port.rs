use crate::features::catalog::products::reporting::application::dto::query::model::CommercialCatalogQuery;
use crate::features::catalog::products::reporting::application::dto::response::CommercialCatalogResponse;
use crate::features::catalog::products::reporting::domain::ReportError;

#[allow(async_fn_in_trait)]
pub trait CommercialCatalogRepositoryPort {
    async fn find_catalog(
        &self,
        query: &CommercialCatalogQuery,
    ) -> Result<Vec<CommercialCatalogResponse>, ReportError>;
}
