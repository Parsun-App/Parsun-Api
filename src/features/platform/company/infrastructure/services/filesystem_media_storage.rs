use std::path::PathBuf;
use uuid::Uuid;

use crate::features::platform::company::application::ports::out::company_media_storage::CompanyMediaStorage;

#[derive(Debug, Clone, Default)]
pub struct FilesystemCompanyMediaStorage;

fn base_path() -> PathBuf {
    PathBuf::from("storage/app/private")
}

impl FilesystemCompanyMediaStorage {
    pub fn new() -> Self {
        Self
    }
}

impl CompanyMediaStorage for FilesystemCompanyMediaStorage {
    async fn store(&self, bytes: &[u8]) -> laravel::Result<String> {
        let relative = format!("company/{}.png", Uuid::new_v4());
        let full_path = base_path().join(&relative);
        if let Some(parent) = full_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|error| laravel::abort_with(500, error.to_string()))?;
        }
        tokio::fs::write(&full_path, bytes)
            .await
            .map_err(|error| laravel::abort_with(500, error.to_string()))?;
        Ok(relative)
    }

    async fn load(&self, path: &str) -> Option<Vec<u8>> {
        tokio::fs::read(base_path().join(path)).await.ok()
    }

    async fn delete(&self, path: Option<&str>) {
        if let Some(path) = path {
            let _ = tokio::fs::remove_file(base_path().join(path)).await;
        }
    }
}
