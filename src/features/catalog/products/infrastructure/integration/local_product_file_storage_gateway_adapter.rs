use crate::features::catalog::products::application::ports::r#out::product_file_storage_gateway::ProductFileStorageGateway;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::shared::infrastructure::storage;

#[derive(Clone, Default)]
pub struct LocalProductFileStorageGatewayAdapter;

impl LocalProductFileStorageGatewayAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl ProductFileStorageGateway for LocalProductFileStorageGatewayAdapter {
    async fn store(&self, filename: &str, bytes: Vec<u8>, _content_type: Option<&str>) -> Result<String, ProductError> {
        if bytes.is_empty() {
            return Err(ProductError::Validation(format!(
                "Failed to store empty file: {filename}"
            )));
        }
        let relative = storage::unique_path(filename);
        let disk = storage::uploads().map_err(|error| ProductError::Infrastructure(error.to_string()))?;
        disk.put(&relative, bytes)
            .await
            .map_err(|error| ProductError::Infrastructure(error.to_string()))?;
        Ok(relative)
    }

    async fn remove(&self, file_path: &str) -> Result<(), ProductError> {
        let disk = storage::uploads().map_err(|error| ProductError::Infrastructure(error.to_string()))?;
        disk.delete(file_path)
            .await
            .map_err(|error| ProductError::Infrastructure(error.to_string()))
    }

    async fn load(&self, file_path: &str) -> Result<Vec<u8>, ProductError> {
        let disk = storage::uploads().map_err(|error| ProductError::Infrastructure(error.to_string()))?;
        let bytes = disk
            .get(file_path)
            .await
            .map_err(|error| ProductError::Infrastructure(error.to_string()))?;
        Ok(bytes.to_vec())
    }
}
