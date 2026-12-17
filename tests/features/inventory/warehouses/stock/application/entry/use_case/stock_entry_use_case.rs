use app::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;
use app::features::inventory::warehouses::stock::application::dto::response::stock_batch_item::StockBatchItem;
use app::features::inventory::warehouses::stock::application::entry::request::stock_entry_request::StockEntryRequest;
use app::features::inventory::warehouses::stock::application::entry::use_case::stock_entry_use_case::StockEntryUseCase;
use app::features::inventory::warehouses::stock::application::exceptions::StockError;
use app::features::inventory::warehouses::stock::domain::entity::warehouse_stock::WarehouseStock;
use app::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use app::features::inventory::warehouses::stock::domain::valueobjects::reference_type::ReferenceType;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::warehouses::management::domain::repository::warehouse_repository::FakeWarehouseRepository;
use crate::warehouses::stock::application::ports::out::stock_catalog_gateway::FakeStockCatalogGateway;
use crate::warehouses::stock::domain::repository::stock_movement_repository::FakeStockMovementRepository;
use crate::warehouses::stock::domain::repository::warehouse_stock_repository::FakeWarehouseStockRepository;

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

fn active_warehouse() -> Warehouse {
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

fn item(product_id: Uuid, quantity: Option<&str>, notes: Option<&str>) -> StockBatchItem {
    StockBatchItem {
        product_id: Some(product_id.to_string()),
        quantity: quantity.map(dec),
        notes: notes.map(str::to_owned),
    }
}

fn request(items: Option<Vec<StockBatchItem>>) -> StockEntryRequest {
    StockEntryRequest { items }
}

#[tokio::test]
async fn creates_stock_and_entry_movement_for_simple_product() {
    let warehouse = active_warehouse();
    let warehouse_id = warehouse.id();
    let product_id = Uuid::new_v4();
    let warehouses = FakeWarehouseRepository::with(vec![warehouse]);
    let stocks = FakeWarehouseStockRepository::new();
    let movements = FakeStockMovementRepository::new();
    let catalog = FakeStockCatalogGateway::new();
    catalog.add_simple(product_id, "P-1", "Product");
    let use_case = StockEntryUseCase::new(warehouses, stocks.clone(), movements.clone(), catalog);

    let responses = use_case
        .execute(
            warehouse_id,
            request(Some(vec![item(product_id, Some("10"), Some("First entry"))])),
        )
        .await
        .expect("entry");

    assert_eq!(responses.len(), 1);
    assert_eq!(responses[0].product_code, "P-1");
    assert_eq!(responses[0].product_name, "Product");
    assert_eq!(responses[0].movement_type, MovementType::Entry);
    assert_eq!(responses[0].quantity, 10.0);
    assert_eq!(responses[0].new_stock, 10.0);
    assert_eq!(responses[0].reference_type, Some(ReferenceType::Manual));
    assert_eq!(responses[0].notes.as_deref(), Some("First entry"));

    let stored = stocks.stored();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].quantity(), dec("10"));
    assert_eq!(movements.stored().len(), 1);
}

#[tokio::test]
async fn adds_to_existing_stock_and_ignores_cached_product_lookups() {
    let warehouse = active_warehouse();
    let warehouse_id = warehouse.id();
    let product_id = Uuid::new_v4();
    let existing = WarehouseStock::reconstitute(
        Uuid::new_v4(),
        warehouse_id,
        product_id,
        dec("4"),
        dec("0"),
        dec("0"),
        String::new(),
        String::new(),
    );
    let warehouses = FakeWarehouseRepository::with(vec![warehouse]);
    let stocks = FakeWarehouseStockRepository::with(vec![existing]);
    let movements = FakeStockMovementRepository::new();
    let catalog = FakeStockCatalogGateway::new();
    catalog.add_simple(product_id, "P-1", "Product");
    let use_case = StockEntryUseCase::new(warehouses, stocks.clone(), movements, catalog);

    let responses = use_case
        .execute(warehouse_id, request(Some(vec![item(product_id, Some("2.5"), None)])))
        .await
        .expect("entry");
    assert_eq!(responses[0].previous_stock, 4.0);
    assert_eq!(responses[0].new_stock, 6.5);
    assert_eq!(stocks.stored()[0].quantity(), dec("6.5"));
}

#[tokio::test]
async fn composite_entry_consumes_components_and_adds_composite() {
    let warehouse = active_warehouse();
    let warehouse_id = warehouse.id();
    let composite_id = Uuid::new_v4();
    let component_id = Uuid::new_v4();
    let existing_component = WarehouseStock::reconstitute(
        Uuid::new_v4(),
        warehouse_id,
        component_id,
        dec("10"),
        dec("0"),
        dec("0"),
        String::new(),
        String::new(),
    );
    let warehouses = FakeWarehouseRepository::with(vec![warehouse]);
    let stocks = FakeWarehouseStockRepository::with(vec![existing_component]);
    let movements = FakeStockMovementRepository::new();
    let catalog = FakeStockCatalogGateway::new();
    catalog.add_composite(composite_id, "KIT", "Kit", vec![(component_id, dec("2"))]);
    catalog.add_simple(component_id, "CMP", "Component");
    let use_case = StockEntryUseCase::new(warehouses, stocks.clone(), movements.clone(), catalog);

    let responses = use_case
        .execute(warehouse_id, request(Some(vec![item(composite_id, Some("3"), None)])))
        .await
        .expect("composite entry");

    assert_eq!(responses.len(), 2);
    assert_eq!(responses[0].movement_type, MovementType::ComponentExit);
    assert_eq!(responses[0].product_id, component_id);
    assert_eq!(responses[0].quantity, 6.0);
    assert_eq!(responses[0].new_stock, 4.0);
    assert_eq!(responses[1].movement_type, MovementType::Entry);
    assert_eq!(responses[1].product_id, composite_id);
    assert_eq!(responses[1].quantity, 3.0);

    let stored = stocks.stored();
    let component_stock = stored
        .iter()
        .find(|stock| stock.product_id() == component_id)
        .expect("component stock");
    assert_eq!(component_stock.quantity(), dec("4"));
    let composite_stock = stored
        .iter()
        .find(|stock| stock.product_id() == composite_id)
        .expect("composite stock");
    assert_eq!(composite_stock.quantity(), dec("3"));
    assert_eq!(movements.stored().len(), 2);
}

#[tokio::test]
async fn composite_entry_rejects_missing_or_insufficient_component_stock() {
    let warehouse = active_warehouse();
    let warehouse_id = warehouse.id();
    let composite_id = Uuid::new_v4();
    let component_id = Uuid::new_v4();
    let stocks = FakeWarehouseStockRepository::new();
    let catalog = FakeStockCatalogGateway::new();
    catalog.add_composite(composite_id, "KIT", "Kit", vec![(component_id, dec("2"))]);
    catalog.add_simple(component_id, "CMP", "Component");

    let use_case = StockEntryUseCase::new(
        FakeWarehouseRepository::with(vec![active_warehouse()]),
        stocks.clone(),
        FakeStockMovementRepository::new(),
        catalog.clone(),
    );
    let error = use_case
        .execute(warehouse_id, request(Some(vec![item(composite_id, Some("1"), None)])))
        .await
        .expect_err("missing component stock");
    assert!(matches!(error, StockError::InsufficientStock { .. }));

    let existing = WarehouseStock::reconstitute(
        Uuid::new_v4(),
        warehouse_id,
        component_id,
        dec("1"),
        dec("0"),
        dec("0"),
        String::new(),
        String::new(),
    );
    let stocks = FakeWarehouseStockRepository::with(vec![existing]);
    let use_case = StockEntryUseCase::new(
        FakeWarehouseRepository::with(vec![active_warehouse()]),
        stocks.clone(),
        FakeStockMovementRepository::new(),
        catalog,
    );
    let error = use_case
        .execute(warehouse_id, request(Some(vec![item(composite_id, Some("1"), None)])))
        .await
        .expect_err("insufficient component stock");
    assert!(matches!(
        error,
        StockError::InsufficientStock { available, requested, .. }
            if available == dec("1") && requested == dec("2")
    ));
    assert_eq!(stocks.stored()[0].quantity(), dec("1"));
}

#[tokio::test]
async fn validates_warehouse_items_products_and_quantities() {
    let warehouse = active_warehouse();
    let warehouse_id = warehouse.id();
    let product_id = Uuid::new_v4();
    let catalog = FakeStockCatalogGateway::new();
    catalog.add_simple(product_id, "P-1", "Product");

    let use_case = StockEntryUseCase::new(
        FakeWarehouseRepository::new(),
        FakeWarehouseStockRepository::new(),
        FakeStockMovementRepository::new(),
        catalog.clone(),
    );
    let error = use_case
        .execute(warehouse_id, request(Some(vec![item(product_id, Some("1"), None)])))
        .await
        .expect_err("missing warehouse");
    assert!(matches!(error, StockError::WarehouseNotFound(_)));

    let mut inactive = active_warehouse();
    inactive.deactivate();
    let use_case = StockEntryUseCase::new(
        FakeWarehouseRepository::with(vec![inactive]),
        FakeWarehouseStockRepository::new(),
        FakeStockMovementRepository::new(),
        catalog.clone(),
    );
    let error = use_case
        .execute(warehouse_id, request(Some(vec![item(product_id, Some("1"), None)])))
        .await
        .expect_err("inactive warehouse");
    assert!(matches!(error, StockError::WarehouseNotActive(_)));

    let use_case = StockEntryUseCase::new(
        FakeWarehouseRepository::with(vec![active_warehouse()]),
        FakeWarehouseStockRepository::new(),
        FakeStockMovementRepository::new(),
        catalog.clone(),
    );
    let error = use_case
        .execute(warehouse_id, request(None))
        .await
        .expect_err("no items");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(warehouse_id, request(Some(Vec::new())))
        .await
        .expect_err("empty items");
    assert!(matches!(error, StockError::Validation(_)));

    let missing_product_id = StockBatchItem {
        product_id: None,
        quantity: Some(dec("1")),
        notes: None,
    };
    let error = use_case
        .execute(warehouse_id, request(Some(vec![missing_product_id])))
        .await
        .expect_err("missing product id");
    assert!(matches!(error, StockError::Validation(_)));

    let bad_id = StockBatchItem {
        product_id: Some("not-a-uuid".into()),
        quantity: Some(dec("1")),
        notes: None,
    };
    let error = use_case
        .execute(warehouse_id, request(Some(vec![bad_id])))
        .await
        .expect_err("invalid product id");
    assert!(matches!(error, StockError::Validation(_)));

    let error = use_case
        .execute(warehouse_id, request(Some(vec![item(product_id, None, None)])))
        .await
        .expect_err("missing quantity");
    assert!(matches!(error, StockError::Validation(_)));

    for quantity in ["0", "-1"] {
        let error = use_case
            .execute(
                warehouse_id,
                request(Some(vec![item(product_id, Some(quantity), None)])),
            )
            .await
            .expect_err("non-positive quantity");
        assert!(matches!(error, StockError::Validation(_)));
    }

    let long_notes = "n".repeat(501);
    let error = use_case
        .execute(
            warehouse_id,
            request(Some(vec![item(product_id, Some("1"), Some(&long_notes))])),
        )
        .await
        .expect_err("long notes");
    assert!(matches!(error, StockError::Validation(_)));

    let error = use_case
        .execute(warehouse_id, request(Some(vec![item(Uuid::new_v4(), Some("1"), None)])))
        .await
        .expect_err("unknown product");
    assert!(matches!(error, StockError::ProductNotFound(_)));
}
