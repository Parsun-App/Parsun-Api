use std::path::PathBuf;

use crate::features::catalog::products::reporting::application::ports::r#out::media_gateway::MediaGateway;
use crate::features::catalog::products::reporting::domain::ReportError;

pub struct FileStorageMediaAdapter {
    root: PathBuf,
}

impl FileStorageMediaAdapter {
    pub fn new() -> Self {
        let root = std::env::var("STORAGE_LOCAL_PATH")
            .or_else(|_| std::env::var("STORAGE_LOCATION"))
            .unwrap_or_else(|_| "./uploads".to_owned());
        Self {
            root: PathBuf::from(root),
        }
    }
}

impl MediaGateway for FileStorageMediaAdapter {
    async fn load(&self, path: &str) -> Result<Vec<u8>, ReportError> {
        tokio::fs::read(self.root.join(path))
            .await
            .map_err(|error| ReportError::Infrastructure(error.to_string()))
    }
}
