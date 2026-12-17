use std::sync::{Arc, Mutex};

use app::features::catalog::products::application::photos::use_case::RemoveProductPhotoUseCase;
use app::features::catalog::products::application::ports::out::product_file_storage_gateway::ProductFileStorageGateway;
use app::features::catalog::products::domain::entity::product::Product;
use app::features::catalog::products::domain::exceptions::ProductError;
use uuid::Uuid;

use crate::products::domain::repository::product_repository::FakeProductRepository;

#[derive(Clone, Default)]
struct FakeStorage {
    removed: Arc<Mutex<Vec<String>>>,
    fail: Arc<Mutex<bool>>,
}

impl ProductFileStorageGateway for FakeStorage {
    async fn store(
        &self,
        _filename: &str,
        _bytes: Vec<u8>,
        _content_type: Option<&str>,
    ) -> Result<String, ProductError> {
        Ok("products/stored.png".into())
    }

    async fn remove(&self, file_path: &str) -> Result<(), ProductError> {
        if *self.fail.lock().expect("lock") {
            return Err(ProductError::Infrastructure("cannot remove".into()));
        }
        self.removed.lock().expect("lock").push(file_path.to_owned());
        Ok(())
    }

    async fn load(&self, _file_path: &str) -> Result<Vec<u8>, ProductError> {
        Ok(Vec::new())
    }
}

fn product_with_photo(category_id: Uuid, photo: Option<&str>) -> Product {
    let mut product = Product::create(
        Some("REMOVE-1"),
        Some("Product"),
        None,
        Some(category_id),
        false,
        None,
        false,
        None,
        None,
        None,
    )
    .expect("product");
    if let Some(photo) = photo {
        product.assign_photo(photo.to_owned());
    }
    product
}

#[tokio::test]
async fn removes_existing_photo_and_clears_product_field() {
    let repository = FakeProductRepository::new();
    let category_id = Uuid::new_v4();
    let existing = product_with_photo(category_id, Some("products/old.png"));
    let id = existing.id();
    repository.add_product(existing);
    let storage = FakeStorage::default();
    let use_case = RemoveProductPhotoUseCase::new(repository.clone(), storage.clone());

    use_case.execute(id).await.expect("removed");
    assert_eq!(
        storage.removed.lock().expect("lock").as_slice(),
        &["products/old.png".to_owned()]
    );
    assert_eq!(repository.stored()[0].photo(), None);
}

#[tokio::test]
async fn succeeds_without_photo_or_when_storage_removal_fails() {
    let repository = FakeProductRepository::new();
    let category_id = Uuid::new_v4();
    let no_photo = product_with_photo(category_id, None);
    let no_photo_id = no_photo.id();
    repository.add_product(no_photo);
    let storage = FakeStorage::default();
    let use_case = RemoveProductPhotoUseCase::new(repository.clone(), storage.clone());

    use_case.execute(no_photo_id).await.expect("nothing to remove");
    assert!(storage.removed.lock().expect("lock").is_empty());

    let with_photo = product_with_photo(category_id, Some("products/old.png"));
    let with_photo_id = with_photo.id();
    repository.add_product(with_photo);
    *storage.fail.lock().expect("lock") = true;
    use_case.execute(with_photo_id).await.expect("ignores storage error");
    let stored = repository.stored();
    let product = stored
        .iter()
        .find(|product| product.id() == with_photo_id)
        .expect("stored");
    assert_eq!(product.photo(), None);
}

#[tokio::test]
async fn returns_not_found_for_missing_product() {
    let repository = FakeProductRepository::new();
    let use_case = RemoveProductPhotoUseCase::new(repository, FakeStorage::default());
    let id = Uuid::new_v4();
    let error = use_case.execute(id).await.expect_err("missing");
    assert!(matches!(error, ProductError::NotFound(found) if found == id));
}
