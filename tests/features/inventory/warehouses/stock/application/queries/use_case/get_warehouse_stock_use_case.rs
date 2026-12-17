use app::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;
use app::features::inventory::warehouses::stock::application::exceptions::StockError;
use app::features::inventory::warehouses::stock::application::queries::use_case::get_warehouse_stock_use_case::GetWarehouseStockUseCase;
use app::features::inventory::warehouses::stock::domain::entity::warehouse_stock::WarehouseStock;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::warehouses::management::domain::repository::warehouse_repository::FakeWarehouseRepository;
use crate::warehouses::stock::domain::repository::warehouse_stock_repository::FakeWarehouseStockRepository;

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

#[tokio::test]
async fn returns_paginated_warehouse_stock_with_product_info() {
    let warehouse = Warehouse::create("WH-1", "Main", None, None, None, None).expect("warehouse");
    let warehouse_id = warehouse.id();
    let product_a = Uuid::new_v4();
    let product_b = Uuid::new_v4();
    let stock_a = WarehouseStock::reconstitute(
        Uuid::new_v4(),
        warehouse_id,
        product_a,
        dec("5"),
        dec("0"),
        dec("1"),
        "2026-01-01".into(),
        "2026-01-02".into(),
    );
    let stock_b = WarehouseStock::reconstitute(
        Uuid::new_v4(),
        warehouse_id,
        product_b,
        dec("8"),
        dec("0"),
        dec("2"),
        "2026-01-03".into(),
        "2026-01-04".into(),
    );
    let stocks = FakeWarehouseStockRepository::with(vec![stock_a, stock_b]);
    stocks.set_product_info(product_a, "A-1", "Product A", false);
    stocks.set_product_info(product_b, "B-1", "Product B", true);
    let use_case = GetWarehouseStockUseCase::new(FakeWarehouseRepository::with(vec![warehouse]), stocks.clone());

    let response = use_case.execute(warehouse_id, -5, 0).await.expect("stock");
    assert_eq!(response.total_elements, 2);
    assert_eq!(response.size, 20);
    assert_eq!(response.number, 0);
    assert_eq!(response.content.len(), 2);
    assert!(response.content.iter().all(|item| item.warehouse_id == warehouse_id));
    let item_b = response
        .content
        .iter()
        .find(|item| item.product_id == product_b)
        .expect("product b");
    assert!(item_b.composite);
    assert_eq!(item_b.product_name, "Product B");
    assert_eq!(item_b.quantity, 8.0);
    assert_eq!(item_b.minimum_stock, 2.0);
    assert_eq!(stocks.paged_calls(), vec![(warehouse_id, 0, 20)]);

    let response = use_case.execute(warehouse_id, 1, 1).await.expect("page");
    assert_eq!(response.total_elements, 2);
    assert_eq!(response.content.len(), 1);
    assert_eq!(response.number, 1);
}

#[tokio::test]
async fn rejects_missing_warehouse() {
    let use_case = GetWarehouseStockUseCase::new(FakeWarehouseRepository::new(), FakeWarehouseStockRepository::new());
    let id = Uuid::new_v4();
    let error = use_case.execute(id, 0, 20).await.expect_err("missing");
    assert!(matches!(error, StockError::WarehouseNotFound(found) if found == id));
}
