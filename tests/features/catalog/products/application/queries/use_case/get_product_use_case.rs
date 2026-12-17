use app::features::catalog::products::application::queries::use_case::GetProductUseCase;
use app::features::catalog::products::domain::entity::product::Product;
use app::features::catalog::products::domain::exceptions::ProductError;
use uuid::Uuid;

use crate::products::domain::repository::product_repository::FakeProductRepository;

#[tokio::test]
async fn returns_product_detail_with_category_and_deletable_flag() {
    let repository = FakeProductRepository::new();
    let category_id = Uuid::new_v4();
    repository.add_category(category_id, "Alimentos");
    let product = Product::create(
        Some("SKU-1"),
        Some("Rice"),
        Some("White"),
        Some(category_id),
        false,
        None,
        false,
        None,
        None,
        None,
    )
    .expect("product");
    let id = product.id();
    repository.add_product(product);
    let use_case = GetProductUseCase::new(repository.clone());

    let response = use_case.execute(id).await.expect("found");
    assert_eq!(response.id, id.to_string());
    assert_eq!(response.code, "SKU-1");
    assert_eq!(response.category_name, "Alimentos");
    assert!(response.deletable);

    repository.mark_external_reference(id);
    let response = use_case.execute(id).await.expect("found referenced");
    assert!(!response.deletable);
}

#[tokio::test]
async fn returns_not_found_for_missing_product() {
    let repository = FakeProductRepository::new();
    let use_case = GetProductUseCase::new(repository);
    let id = Uuid::new_v4();
    let error = use_case.execute(id).await.expect_err("missing");
    assert!(matches!(error, ProductError::NotFound(found) if found == id));
}
