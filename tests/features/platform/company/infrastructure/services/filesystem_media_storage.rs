use app::features::platform::company::application::ports::out::company_media_storage::CompanyMediaStorage;
use app::features::platform::company::infrastructure::services::filesystem_media_storage::FilesystemCompanyMediaStorage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn stores_loads_and_deletes_logo_files(_app: Application) -> laravel::Result<()> {
    let storage = FilesystemCompanyMediaStorage::new();
    let bytes = vec![137, 80, 78, 71, 1, 2, 3];

    let path = storage.store(&bytes).await?;
    assert!(path.starts_with("company/"));
    assert_eq!(storage.load(&path).await, Some(bytes.clone()));

    storage.delete(Some(&path)).await;
    assert_eq!(storage.load(&path).await, None);
    storage.delete(None).await;
    storage.delete(Some("company/does-not-exist.png")).await;
    Ok(())
}
