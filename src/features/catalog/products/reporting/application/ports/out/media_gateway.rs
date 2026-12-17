use crate::features::catalog::products::reporting::domain::ReportError;

#[allow(async_fn_in_trait)]
pub trait MediaGateway {
    async fn load(&self, path: &str) -> Result<Vec<u8>, ReportError>;
}
