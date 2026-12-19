use app::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;
use app::features::inventory::warehouses::stock::application::adjustment::request::stock_adjustment_item::StockAdjustmentItem;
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
        true,
        String::new(),
        String::new(),
    )
}

fn item(product_id: Option<&str>, adjustment: Option<&str>) -> StockAdjustmentItem {
    StockAdjustmentItem {
        product_id: product_id.map(str::to_owned),
        adjustment: adjustment.map(dec),
    }
}

fn request(items: Vec<StockAdjustmentItem>, notes: Option<&str>) -> StockAdjustmentRequest {
    StockAdjustmentRequest {
        items: Some(items),
        notes: notes.map(str::to_owned),
    }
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

#[tokio::test]
async fn adjusts_multiple_products_with_positive_and_negative_deltas() {
    let warehouse = make_warehouse();
    let warehouse_id = warehouse.id();
    let first_id = Uuid::new_v4();
    let second_id = Uuid::new_v4();
    let stocks = FakeWarehouseStockRepository::with(vec![
        stock(warehouse_id, first_id, "10"),
        stock(warehouse_id, second_id, "5"),
    ]);
    let movements = FakeStockMovementRepository::new();
    let catalog = FakeStockCatalogGateway::new();
    catalog.add_simple(first_id, "P-1", "Product one");
    catalog.add_simple(second_id, "P-2", "Product two");
    let use_case = StockAdjustmentUseCase::new(
        FakeWarehouseRepository::with(vec![warehouse]),
        stocks.clone(),
        movements.clone(),
        catalog,
    );

    let responses = use_case
        .execute(
            warehouse_id,
            request(
                vec![
                    item(Some(&first_id.to_string()), Some("2")),
                    item(Some(&second_id.to_string()), Some("-3")),
                ],
                Some("Counted"),
            ),
        )
        .await
        .expect("adjust");

    assert_eq!(responses.len(), 2);
    assert_eq!(responses[0].movement_type, MovementType::Adjustment);
    assert_eq!(responses[0].quantity, 2.0);
    assert_eq!(responses[0].previous_stock, 10.0);
    assert_eq!(responses[0].new_stock, 12.0);
    assert_eq!(responses[0].notes.as_deref(), Some("Counted"));
    assert_eq!(responses[1].quantity, 3.0);
    assert_eq!(responses[1].previous_stock, 5.0);
    assert_eq!(responses[1].new_stock, 2.0);
    assert_eq!(movements.stored().len(), 2);
    let stored = stocks.stored();
    assert_eq!(
        stored.iter().find(|item| item.product_id() == first_id).map(|item| item.quantity()),
        Some(dec("12"))
    );
    assert_eq!(
        stored.iter().find(|item| item.product_id() == second_id).map(|item| item.quantity()),
        Some(dec("2"))
    );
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

    let responses = use_case
        .execute(
            warehouse_id,
            request(vec![item(Some(&product_id.to_string()), Some("3"))], None),
        )
        .await
        .expect("adjust");
    assert_eq!(responses.len(), 1);
    assert_eq!(responses[0].previous_stock, 0.0);
    assert_eq!(responses[0].new_stock, 3.0);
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

    let build = |warehouses: FakeWarehouseRepository, stocks: FakeWarehouseStockRepository| {
        StockAdjustmentUseCase::new(
            warehouses,
            stocks,
            FakeStockMovementRepository::new(),
            catalog.clone(),
        )
    };
    let use_case = build(FakeWarehouseRepository::with(vec![warehouse]), FakeWarehouseStockRepository::new());

    let error = use_case
        .execute(warehouse_id, request(Vec::new(), None))
        .await
        .expect_err("empty items");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(warehouse_id, request(vec![item(None, Some("1"))], None))
        .await
        .expect_err("missing product");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(warehouse_id, request(vec![item(Some("not-uuid"), Some("1"))], None))
        .await
        .expect_err("bad product id");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(
            warehouse_id,
            request(vec![item(Some(&product_id.to_string()), None)], None),
        )
        .await
        .expect_err("missing adjustment");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(
            warehouse_id,
            request(vec![item(Some(&product_id.to_string()), Some("0"))], None),
        )
        .await
        .expect_err("zero adjustment");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(
            warehouse_id,
            request(
                vec![
                    item(Some(&product_id.to_string()), Some("1")),
                    item(Some(&product_id.to_string()), Some("2")),
                ],
                None,
            ),
        )
        .await
        .expect_err("duplicate product");
    assert!(matches!(error, StockError::Validation(_)));
    let long_notes = "n".repeat(501);
    let error = use_case
        .execute(
            warehouse_id,
            request(
                vec![item(Some(&product_id.to_string()), Some("1"))],
                Some(&long_notes),
            ),
        )
        .await
        .expect_err("long notes");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(
            warehouse_id,
            request(vec![item(Some(&Uuid::new_v4().to_string()), Some("1"))], None),
        )
        .await
        .expect_err("unknown product");
    assert!(matches!(error, StockError::ProductNotFound(_)));

    let stocks = FakeWarehouseStockRepository::with(vec![stock(warehouse_id, product_id, "2")]);
    let error = build(FakeWarehouseRepository::with(vec![make_warehouse()]), stocks)
        .execute(
            warehouse_id,
            request(vec![item(Some(&product_id.to_string()), Some("-3"))], None),
        )
        .await
        .expect_err("negative resulting stock");
    assert!(matches!(error, StockError::Validation(_)));

    let error = build(FakeWarehouseRepository::new(), FakeWarehouseStockRepository::new())
        .execute(
            warehouse_id,
            request(vec![item(Some(&product_id.to_string()), Some("1"))], None),
        )
        .await
        .expect_err("missing warehouse");
    assert!(matches!(error, StockError::WarehouseNotFound(_)));

    let mut inactive = make_warehouse();
    inactive.deactivate();
    let error = build(FakeWarehouseRepository::with(vec![inactive]), FakeWarehouseStockRepository::new())
        .execute(
            warehouse_id,
            request(vec![item(Some(&product_id.to_string()), Some("1"))], None),
        )
        .await
        .expect_err("inactive warehouse");
    assert!(matches!(error, StockError::WarehouseNotActive(_)));
}
