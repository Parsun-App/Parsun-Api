use app::features::catalog::products::application::delete::use_case::DeleteProductUseCase;
use app::features::catalog::products::domain::entity::product::Product;
use app::features::catalog::products::domain::exceptions::ProductError;
use uuid::Uuid;

use crate::products::domain::repository::product_repository::FakeProductRepository;

fn product() -> Product {
    Product::create(
        Some("DELETE-1"),
        Some("Deletable"),
        None,
        Some(Uuid::new_v4()),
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
async fn deletes_product_and_component_references() {
    let repository = FakeProductRepository::new();
    let existing = product();
    let id = existing.id();
    repository.add_product(existing);
    let use_case = DeleteProductUseCase::new(repository.clone());

    use_case.execute(id).await.expect("deleted");
    assert_eq!(repository.deleted(), vec![id]);
    assert_eq!(repository.deleted_component_references(), vec![id]);
    assert!(repository.stored().is_empty());
}

#[tokio::test]
async fn rejects_missing_product() {
    let repository = FakeProductRepository::new();
    let use_case = DeleteProductUseCase::new(repository);
    let id = Uuid::new_v4();
    let error = use_case.execute(id).await.expect_err("missing");
    assert!(matches!(error, ProductError::NotFound(found) if found == id));
}

#[tokio::test]
async fn propagates_reference_conflict() {
    let repository = FakeProductRepository::new();
    let existing = product();
    let id = existing.id();
    repository.add_product(existing);
    repository.mark_reference(id);
    let use_case = DeleteProductUseCase::new(repository.clone());

    let error = use_case.execute(id).await.expect_err("has references");
    assert!(matches!(error, ProductError::HasAssociatedRecords(found) if found == id));
    assert_eq!(repository.stored().len(), 1);
}
