use uuid::Uuid;

use crate::features::platform::company::application::ports::out::company_media_storage::CompanyMediaStorage;
use crate::shared::infrastructure::storage;

#[derive(Debug, Clone, Default)]
pub struct FilesystemCompanyMediaStorage;

impl FilesystemCompanyMediaStorage {
    pub fn new() -> Self {
        Self
    }
}

impl CompanyMediaStorage for FilesystemCompanyMediaStorage {
    async fn store(&self, bytes: &[u8]) -> laravel::Result<String> {
        let relative = format!("company/{}.png", Uuid::new_v4());
        let disk = storage::uploads()?;
        disk.put(&relative, bytes).await?;
        Ok(relative)
    }

    async fn load(&self, path: &str) -> Option<Vec<u8>> {
        let disk = storage::uploads().ok()?;
        disk.get(path).await.ok().map(|bytes| bytes.to_vec())
    }

    async fn delete(&self, path: Option<&str>) {
        if let Some(path) = path {
            if let Ok(disk) = storage::uploads() {
                let _ = disk.delete(path).await;
            }
        }
    }
}
