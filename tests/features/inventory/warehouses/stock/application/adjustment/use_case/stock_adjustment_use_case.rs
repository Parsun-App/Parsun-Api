use app::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;
use app::features::inventory::warehouses::stock::application::adjustment::request::stock_adjustment_request::StockAdjustmentRequest;
use app::features::inventory::warehouses::stock::application::adjustment::use_case::stock_adjustment_use_case::StockAdjustmentUseCase;
use app::features::inventory::warehouses::stock::application::exceptions::StockError;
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

fn request(product_id: Option<&str>, quantity: Option<&str>, notes: Option<&str>) -> StockAdjustmentRequest {
    StockAdjustmentRequest {
        product_id: product_id.map(str::to_owned),
        new_quantity: quantity.map(dec),
        notes: notes.map(str::to_owned),
    }
}

#[tokio::test]
async fn adjusts_existing_stock_and_records_delta() {
    let warehouse = make_warehouse();
    let warehouse_id = warehouse.id();
    let product_id = Uuid::new_v4();
    let existing = WarehouseStock::reconstitute(
        Uuid::new_v4(),
        warehouse_id,
        product_id,
        dec("10"),
        dec("0"),
        dec("0"),
        String::new(),
        String::new(),
    );
    let stocks = FakeWarehouseStockRepository::with(vec![existing]);
    let movements = FakeStockMovementRepository::new();
    let catalog = FakeStockCatalogGateway::new();
    catalog.add_simple(product_id, "P-1", "Product");
    let use_case = StockAdjustmentUseCase::new(
        FakeWarehouseRepository::with(vec![warehouse]),
        stocks.clone(),
        movements.clone(),
        catalog.clone(),
    );

    let response = use_case
        .execute(
            warehouse_id,
            request(Some(&product_id.to_string()), Some("7"), Some("Counted")),
        )
        .await
        .expect("adjust");
    assert_eq!(response.movement_type, MovementType::Adjustment);
    assert_eq!(response.quantity, 3.0);
    assert_eq!(response.previous_stock, 10.0);
    assert_eq!(response.new_stock, 7.0);
    assert_eq!(response.notes.as_deref(), Some("Counted"));
    assert_eq!(stocks.stored()[0].quantity(), dec("7"));
    assert_eq!(movements.stored().len(), 1);

    let response = use_case
        .execute(warehouse_id, request(Some(&product_id.to_string()), Some("12"), None))
        .await
        .expect("increase");
    assert_eq!(response.quantity, 5.0);
    assert_eq!(response.new_stock, 12.0);
}

#[tokio::test]
async fn creates_stock_row_when_adjusting_new_product() {
    let warehouse = make_warehouse();
    let warehouse_id = warehouse.id();
    let product_id = Uuid::new_v4();
    let stocks = FakeWarehouseStockRepository::new();
    let catalog = FakeStockCatalogGateway::new();
    catalog.add_simple(product_id, "P-1", "Product");
    let use_case = StockAdjustmentUseCase::new(
        FakeWarehouseRepository::with(vec![warehouse]),
        stocks.clone(),
        FakeStockMovementRepository::new(),
        catalog,
    );

    let response = use_case
        .execute(warehouse_id, request(Some(&product_id.to_string()), Some("3"), None))
        .await
        .expect("adjust");
    assert_eq!(response.previous_stock, 0.0);
    assert_eq!(response.new_stock, 3.0);
    assert_eq!(stocks.stored().len(), 1);
    assert_eq!(stocks.stored()[0].quantity(), dec("3"));
}

#[tokio::test]
async fn rejects_invalid_adjustment_requests() {
    let warehouse = make_warehouse();
    let warehouse_id = warehouse.id();
    let product_id = Uuid::new_v4();
    let catalog = FakeStockCatalogGateway::new();
    catalog.add_simple(product_id, "P-1", "Product");
    let use_case = StockAdjustmentUseCase::new(
        FakeWarehouseRepository::with(vec![warehouse]),
        FakeWarehouseStockRepository::new(),
        FakeStockMovementRepository::new(),
        catalog.clone(),
    );

    let error = use_case
        .execute(warehouse_id, request(None, Some("1"), None))
        .await
        .expect_err("missing product");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(warehouse_id, request(Some("not-uuid"), Some("1"), None))
        .await
        .expect_err("bad product id");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(warehouse_id, request(Some(&product_id.to_string()), None, None))
        .await
        .expect_err("missing quantity");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(warehouse_id, request(Some(&product_id.to_string()), Some("-1"), None))
        .await
        .expect_err("negative quantity");
    assert!(matches!(error, StockError::Validation(_)));
    let long_notes = "n".repeat(501);
    let error = use_case
        .execute(
            warehouse_id,
            request(Some(&product_id.to_string()), Some("1"), Some(&long_notes)),
        )
        .await
        .expect_err("long notes");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(
            warehouse_id,
            request(Some(&Uuid::new_v4().to_string()), Some("1"), None),
        )
        .await
        .expect_err("unknown product");
    assert!(matches!(error, StockError::ProductNotFound(_)));

    let error = StockAdjustmentUseCase::new(
        FakeWarehouseRepository::new(),
        FakeWarehouseStockRepository::new(),
        FakeStockMovementRepository::new(),
        catalog.clone(),
    )
    .execute(warehouse_id, request(Some(&product_id.to_string()), Some("1"), None))
    .await
    .expect_err("missing warehouse");
    assert!(matches!(error, StockError::WarehouseNotFound(_)));

    let mut inactive = make_warehouse();
    inactive.deactivate();
    let error = StockAdjustmentUseCase::new(
        FakeWarehouseRepository::with(vec![inactive]),
        FakeWarehouseStockRepository::new(),
        FakeStockMovementRepository::new(),
        catalog,
    )
    .execute(warehouse_id, request(Some(&product_id.to_string()), Some("1"), None))
    .await
    .expect_err("inactive warehouse");
    assert!(matches!(error, StockError::WarehouseNotActive(_)));
}
