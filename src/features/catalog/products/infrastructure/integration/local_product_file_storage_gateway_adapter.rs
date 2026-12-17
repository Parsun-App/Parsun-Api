use std::path::{Component, Path, PathBuf};

use uuid::Uuid;

use crate::features::catalog::products::application::ports::r#out::product_file_storage_gateway::ProductFileStorageGateway;
use crate::features::catalog::products::domain::exceptions::ProductError;

#[derive(Clone)]
pub struct LocalProductFileStorageGatewayAdapter {
    root: PathBuf,
}

impl Default for LocalProductFileStorageGatewayAdapter {
    fn default() -> Self {
        let root = std::env::var("STORAGE_LOCAL_PATH")
            .or_else(|_| std::env::var("STORAGE_LOCATION"))
            .unwrap_or_else(|_| "./uploads".to_owned());
        Self { root: PathBuf::from(root) }
    }
}

impl LocalProductFileStorageGatewayAdapter {
    pub fn new() -> Self {
        Self::default()
    }

    fn is_safe(path: &Path) -> bool {
        path.components().all(|component| {
            !matches!(component, Component::ParentDir | Component::RootDir | Component::Prefix(_))
        })
    }
}

impl ProductFileStorageGateway for LocalProductFileStorageGatewayAdapter {
    async fn store(
        &self,
        filename: &str,
        bytes: Vec<u8>,
        _content_type: Option<&str>,
    ) -> Result<String, ProductError> {
        if bytes.is_empty() {
            return Err(ProductError::Validation(format!(
                "Failed to store empty file: {filename}"
            )));
        }
        let directory = match filename.rfind('/') {
            Some(index) => &filename[..=index],
            None => "",
        };
        let extension = match filename.rfind('.') {
            Some(index) if index >= filename.rfind('/').map(|value| value + 1).unwrap_or(0) => {
                &filename[index..]
            }
            _ => "",
        };
        let relative = format!("{directory}{}{extension}", Uuid::new_v4());
        let relative_path = PathBuf::from(&relative);
        if !Self::is_safe(&relative_path) {
            return Err(ProductError::Validation(
                "Cannot store file outside storage directory".into(),
            ));
        }
        let destination = self.root.join(&relative_path);
        if let Some(parent) = destination.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|error| ProductError::Infrastructure(error.to_string()))?;
        }
        tokio::fs::write(&destination, bytes)
            .await
            .map_err(|error| ProductError::Infrastructure(error.to_string()))?;
        Ok(relative)
    }

    async fn remove(&self, file_path: &str) -> Result<(), ProductError> {
        let relative = PathBuf::from(file_path);
        if !Self::is_safe(&relative) {
            return Err(ProductError::Validation(
                "Cannot delete file outside storage directory".into(),
            ));
        }
        let destination = self.root.join(relative);
        match tokio::fs::remove_file(destination).await {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(ProductError::Infrastructure(error.to_string())),
        }
    }

    async fn load(&self, file_path: &str) -> Result<Vec<u8>, ProductError> {
        let relative = PathBuf::from(file_path);
        if !Self::is_safe(&relative) {
            return Err(ProductError::Validation(
                "Cannot read file outside storage directory".into(),
            ));
        }
        let destination = self.root.join(relative);
        tokio::fs::read(destination)
            .await
            .map_err(|error| ProductError::Infrastructure(error.to_string()))
    }
}
