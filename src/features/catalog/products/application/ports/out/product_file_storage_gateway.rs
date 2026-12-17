use crate::features::catalog::products::domain::exceptions::ProductError;

#[allow(async_fn_in_trait)]
pub trait ProductFileStorageGateway {
    async fn store(
        &self,
        filename: &str,
        bytes: Vec<u8>,
        content_type: Option<&str>,
    ) -> Result<String, ProductError>;
    async fn remove(&self, file_path: &str) -> Result<(), ProductError>;
    async fn load(&self, file_path: &str) -> Result<Vec<u8>, ProductError>;
}
