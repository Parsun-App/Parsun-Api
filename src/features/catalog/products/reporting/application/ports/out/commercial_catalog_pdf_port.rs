use crate::features::catalog::products::reporting::application::dto::response::CommercialCatalogResponse;
use crate::features::catalog::products::reporting::domain::ReportError;

#[allow(async_fn_in_trait)]
pub trait CommercialCatalogPdfPort {
    async fn generate_pdf(
        &self,
        items: &[CommercialCatalogResponse],
    ) -> Result<Vec<u8>, ReportError>;
}
