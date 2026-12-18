use crate::features::catalog::products::reporting::application::ports::r#out::media_gateway::MediaGateway;
use crate::features::catalog::products::reporting::domain::ReportError;
use crate::shared::infrastructure::storage;

#[derive(Clone, Default)]
pub struct FileStorageMediaAdapter;

impl FileStorageMediaAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl MediaGateway for FileStorageMediaAdapter {
    async fn load(&self, path: &str) -> Result<Vec<u8>, ReportError> {
        let disk = storage::uploads().map_err(|error| ReportError::Infrastructure(error.to_string()))?;
        let bytes = disk
            .get(path)
            .await
            .map_err(|error| ReportError::Infrastructure(error.to_string()))?;
        Ok(bytes.to_vec())
    }
}
