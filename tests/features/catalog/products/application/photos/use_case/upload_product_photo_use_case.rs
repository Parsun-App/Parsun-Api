use std::sync::{Arc, Mutex};

use app::features::catalog::products::application::photos::use_case::UploadProductPhotoUseCase;
use app::features::catalog::products::application::ports::out::product_file_storage_gateway::ProductFileStorageGateway;
use app::features::catalog::products::domain::entity::product::Product;
use app::features::catalog::products::domain::exceptions::ProductError;
use uuid::Uuid;

use crate::products::domain::repository::product_repository::FakeProductRepository;

#[derive(Clone, Default)]
struct FakeStorage {
    stored: Arc<Mutex<Vec<(String, Vec<u8>, Option<String>)>>>,
    removed: Arc<Mutex<Vec<String>>>,
    next_path: Arc<Mutex<Option<String>>>,
    remove_error: Arc<Mutex<bool>>,
}

impl ProductFileStorageGateway for FakeStorage {
    async fn store(&self, filename: &str, bytes: Vec<u8>, content_type: Option<&str>) -> Result<String, ProductError> {
        self.stored
            .lock()
            .expect("lock")
            .push((filename.to_owned(), bytes, content_type.map(str::to_owned)));
        Ok(self
            .next_path
            .lock()
            .expect("lock")
            .take()
            .unwrap_or_else(|| "products/generated.png".into()))
    }

    async fn remove(&self, file_path: &str) -> Result<(), ProductError> {
        if *self.remove_error.lock().expect("lock") {
            return Err(ProductError::Infrastructure("cannot delete".into()));
        }
        self.removed.lock().expect("lock").push(file_path.to_owned());
        Ok(())
    }

    async fn load(&self, _file_path: &str) -> Result<Vec<u8>, ProductError> {
        Ok(Vec::new())
    }
}

fn product(category_id: Uuid) -> Product {
    Product::create(
        Some("PHOTO-1"),
        Some("Photo product"),
        None,
        Some(category_id),
        false,
        None,
        false,
        None,
        None,
        None,
    )
    .expect("product")
}

#[tokio::test]
async fn uploads_photo_replacing_previous_file_and_persisting_path() {
    let repository = FakeProductRepository::new();
    let category_id = Uuid::new_v4();
    repository.add_category(category_id, "Alimentos");
    let mut existing = product(category_id);
    existing.assign_photo("products/old.png".into());
    let id = existing.id();
    repository.add_product(existing);
    let storage = FakeStorage::default();
    *storage.next_path.lock().expect("lock") = Some("products/new.png".into());
    let use_case = UploadProductPhotoUseCase::new(repository.clone(), storage.clone());

    let response = use_case
        .execute(id, "photo.png", b"image-bytes".to_vec(), Some("image/png"))
        .await
        .expect("uploaded");

    assert_eq!(response.photo.as_deref(), Some("products/new.png"));
    assert_eq!(
        storage.removed.lock().expect("lock").as_slice(),
        &["products/old.png".to_owned()]
    );
    let stored = storage.stored.lock().expect("lock");
    assert_eq!(stored[0].0, "products/photo.png");
    assert_eq!(stored[0].1, b"image-bytes");
    assert_eq!(stored[0].2.as_deref(), Some("image/png"));
    assert_eq!(repository.stored()[0].photo(), Some("products/new.png"));
}

#[tokio::test]
async fn ignores_previous_file_removal_errors_and_returns_not_found_for_missing_product() {
    let repository = FakeProductRepository::new();
    let category_id = Uuid::new_v4();
    repository.add_category(category_id, "Alimentos");
    let mut existing = product(category_id);
    existing.assign_photo("products/old.png".into());
    let id = existing.id();
    repository.add_product(existing);
    let storage = FakeStorage::default();
    *storage.remove_error.lock().expect("lock") = true;
    let use_case = UploadProductPhotoUseCase::new(repository.clone(), storage.clone());

    use_case
        .execute(id, "photo.png", b"bytes".to_vec(), None)
        .await
        .expect("upload still succeeds");
    assert_eq!(repository.stored()[0].photo(), Some("products/generated.png"));

    let missing = Uuid::new_v4();
    let error = use_case
        .execute(missing, "photo.png", b"bytes".to_vec(), None)
        .await
        .expect_err("missing product");
    assert!(matches!(error, ProductError::NotFound(found) if found == missing));
}
