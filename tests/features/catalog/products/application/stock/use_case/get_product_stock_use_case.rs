use app::features::catalog::products::application::stock::use_case::GetProductStockUseCase;
use app::features::catalog::products::domain::entity::product::Product;
use app::features::catalog::products::domain::exceptions::ProductError;
use app::features::catalog::products::domain::repository::StockRecord;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::products::domain::repository::product_repository::FakeProductRepository;

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

#[tokio::test]
async fn returns_stock_by_warehouse_for_existing_product() {
    let repository = FakeProductRepository::new();
    let category = Uuid::new_v4();
    let product = Product::create(
        Some("STOCK-1"),
        Some("Stocked"),
        None,
        Some(category),
        false,
        None,
        false,
        None,
        None,
        None,
    )
    .expect("product");
    let product_id = product.id();
    let warehouse_id = Uuid::new_v4();
    repository.add_product(product);
    repository.set_stock(
        product_id,
        vec![StockRecord {
            warehouse_id,
            warehouse_code: Some("W-1".into()),
            warehouse_name: "Main".into(),
            warehouse_exists: true,
            quantity: dec("10"),
            reserved: dec("2"),
            available: dec("8"),
            minimum_stock: dec("3"),
            last_movement_at: Some("2026-01-01T10:00:00".into()),
        }],
    );
    let use_case = GetProductStockUseCase::new(repository);

    let response = use_case.execute(product_id).await.expect("stock");
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].warehouse_id, warehouse_id.to_string());
    assert_eq!(response[0].warehouse_name, "Main");
    assert_eq!(response[0].quantity, dec("10"));
    assert_eq!(response[0].minimum_stock, dec("3"));
    assert_eq!(response[0].last_movement_at.as_deref(), Some("2026-01-01T10:00:00"));
}

#[tokio::test]
async fn rejects_missing_product() {
    let repository = FakeProductRepository::new();
    let use_case = GetProductStockUseCase::new(repository);
    let id = Uuid::new_v4();
    let error = use_case.execute(id).await.expect_err("missing");
    assert!(matches!(error, ProductError::NotFound(found) if found == id));
}
