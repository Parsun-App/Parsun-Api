use app::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;
use app::features::inventory::warehouses::stock::application::dto::response::stock_batch_item::StockBatchItem;
use app::features::inventory::warehouses::stock::application::exceptions::StockError;
use app::features::inventory::warehouses::stock::application::exit::request::stock_exit_request::StockExitRequest;
use app::features::inventory::warehouses::stock::application::exit::use_case::stock_exit_use_case::StockExitUseCase;
use app::features::inventory::warehouses::stock::domain::entity::warehouse_stock::WarehouseStock;
use app::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::warehouses::management::domain::repository::warehouse_repository::FakeWarehouseRepository;
use crate::warehouses::stock::application::ports::out::stock_catalog_gateway::FakeStockCatalogGateway;
use crate::warehouses::stock::domain::repository::stock_movement_repository::FakeStockMovementRepository;
use crate::warehouses::stock::domain::repository::warehouse_stock_repository::FakeWarehouseStockRepository;

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

fn make_warehouse() -> Warehouse {
    Warehouse::reconstitute(
        Uuid::from_u128(1),
        "WH-1".into(),
        "Main".into(),
        None,
        None,
        None,
        None,
        true,
        String::new(),
        String::new(),
    )
}

fn stock(warehouse_id: Uuid, product_id: Uuid, quantity: &str) -> WarehouseStock {
    WarehouseStock::reconstitute(
        Uuid::new_v4(),
        warehouse_id,
        product_id,
        dec(quantity),
        dec("0"),
        dec("0"),
        String::new(),
        String::new(),
    )
}

fn item(product_id: Uuid, quantity: Option<&str>, notes: Option<&str>) -> StockBatchItem {
    StockBatchItem {
        product_id: Some(product_id.to_string()),
        quantity: quantity.map(dec),
        notes: notes.map(str::to_owned),
    }
}

#[tokio::test]
async fn removes_stock_and_records_exit_movement() {
    let warehouse = make_warehouse();
    let warehouse_id = warehouse.id();
    let product_id = Uuid::new_v4();
    let stocks = FakeWarehouseStockRepository::with(vec![stock(warehouse_id, product_id, "10")]);
    let movements = FakeStockMovementRepository::new();
    let catalog = FakeStockCatalogGateway::new();
    catalog.add_simple(product_id, "P-1", "Product");
    let use_case = StockExitUseCase::new(
        FakeWarehouseRepository::with(vec![warehouse]),
        stocks.clone(),
        movements.clone(),
        catalog,
    );

    let responses = use_case
        .execute(
            warehouse_id,
            StockExitRequest {
                items: Some(vec![item(product_id, Some("4"), Some("Sold"))]),
            },
        )
        .await
        .expect("exit");
    assert_eq!(responses.len(), 1);
    assert_eq!(responses[0].movement_type, MovementType::Exit);
    assert_eq!(responses[0].quantity, 4.0);
    assert_eq!(responses[0].previous_stock, 10.0);
    assert_eq!(responses[0].new_stock, 6.0);
    assert_eq!(responses[0].notes.as_deref(), Some("Sold"));
    assert_eq!(stocks.stored()[0].quantity(), dec("6"));
    assert_eq!(movements.stored().len(), 1);
}

#[tokio::test]
async fn validates_all_items_before_mutating_stock() {
    let warehouse = make_warehouse();
    let warehouse_id = warehouse.id();
    let product_a = Uuid::new_v4();
    let product_b = Uuid::new_v4();
    let stocks = FakeWarehouseStockRepository::with(vec![
        stock(warehouse_id, product_a, "10"),
        stock(warehouse_id, product_b, "1"),
    ]);
    let movements = FakeStockMovementRepository::new();
    let catalog = FakeStockCatalogGateway::new();
    catalog.add_simple(product_a, "A", "Product A");
    catalog.add_simple(product_b, "B", "Product B");
    let use_case = StockExitUseCase::new(
        FakeWarehouseRepository::with(vec![warehouse]),
        stocks.clone(),
        movements.clone(),
        catalog,
    );

    let error = use_case
        .execute(
            warehouse_id,
            StockExitRequest {
                items: Some(vec![item(product_a, Some("2"), None), item(product_b, Some("5"), None)]),
            },
        )
        .await
        .expect_err("insufficient for second");
    assert!(matches!(
        error,
        StockError::InsufficientStock { product_id, .. } if product_id == product_b
    ));
    assert_eq!(stocks.stored()[0].quantity(), dec("10"));
    assert_eq!(stocks.stored()[1].quantity(), dec("1"));
    assert!(movements.stored().is_empty());
}

#[tokio::test]
async fn rejects_missing_warehouse_inactive_warehouse_product_not_in_warehouse_and_validation() {
    let warehouse = make_warehouse();
    let warehouse_id = warehouse.id();
    let product_id = Uuid::new_v4();
    let catalog = FakeStockCatalogGateway::new();
    catalog.add_simple(product_id, "P-1", "Product");

    let use_case = StockExitUseCase::new(
        FakeWarehouseRepository::new(),
        FakeWarehouseStockRepository::new(),
        FakeStockMovementRepository::new(),
        catalog.clone(),
    );
    let error = use_case
        .execute(
            warehouse_id,
            StockExitRequest {
                items: Some(vec![item(product_id, Some("1"), None)]),
            },
        )
        .await
        .expect_err("missing warehouse");
    assert!(matches!(error, StockError::WarehouseNotFound(_)));

    let mut inactive = make_warehouse();
    inactive.deactivate();
    let use_case = StockExitUseCase::new(
        FakeWarehouseRepository::with(vec![inactive]),
        FakeWarehouseStockRepository::new(),
        FakeStockMovementRepository::new(),
        catalog.clone(),
    );
    let error = use_case
        .execute(
            warehouse_id,
            StockExitRequest {
                items: Some(vec![item(product_id, Some("1"), None)]),
            },
        )
        .await
        .expect_err("inactive warehouse");
    assert!(matches!(error, StockError::WarehouseNotActive(_)));

    let use_case = StockExitUseCase::new(
        FakeWarehouseRepository::with(vec![make_warehouse()]),
        FakeWarehouseStockRepository::new(),
        FakeStockMovementRepository::new(),
        catalog.clone(),
    );
    let error = use_case
        .execute(warehouse_id, StockExitRequest { items: None })
        .await
        .expect_err("no items");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(
            warehouse_id,
            StockExitRequest {
                items: Some(vec![item(product_id, Some("0"), None)]),
            },
        )
        .await
        .expect_err("zero quantity");
    assert!(matches!(error, StockError::Validation(_)));

    let error = use_case
        .execute(
            warehouse_id,
            StockExitRequest {
                items: Some(vec![item(product_id, Some("1"), None)]),
            },
        )
        .await
        .expect_err("product not in warehouse");
    assert!(matches!(error, StockError::ProductNotInWarehouse { .. }));

    let error = use_case
        .execute(
            warehouse_id,
            StockExitRequest {
                items: Some(vec![item(Uuid::new_v4(), Some("1"), None)]),
            },
        )
        .await
        .expect_err("missing product");
    assert!(matches!(error, StockError::ProductNotFound(_)));
}
