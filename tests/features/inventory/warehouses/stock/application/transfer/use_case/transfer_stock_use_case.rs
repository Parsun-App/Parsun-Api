use app::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;
use app::features::inventory::warehouses::stock::application::exceptions::StockError;
use app::features::inventory::warehouses::stock::application::transfer::request::transfer_stock_item::TransferStockItem;
use app::features::inventory::warehouses::stock::application::transfer::request::transfer_stock_request::TransferStockRequest;
use app::features::inventory::warehouses::stock::application::transfer::use_case::transfer_stock_use_case::TransferStockUseCase;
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

fn warehouse(code: &str) -> Warehouse {
    let id = if code.contains("DST") {
        Uuid::from_u128(2)
    } else if code.contains("INACTIVE") {
        Uuid::from_u128(4)
    } else {
        Uuid::from_u128(1)
    };
    Warehouse::reconstitute(
        id,
        code.to_uppercase(),
        code.to_owned(),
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

fn item(product_id: Option<&str>, quantity: Option<&str>) -> TransferStockItem {
    TransferStockItem {
        product_id: product_id.map(str::to_owned),
        quantity: quantity.map(dec),
    }
}

fn request(
    destination: Option<&str>,
    items: Vec<TransferStockItem>,
    notes: Option<&str>,
) -> TransferStockRequest {
    TransferStockRequest {
        destination_warehouse_id: destination.map(str::to_owned),
        items: Some(items),
        notes: notes.map(str::to_owned),
    }
}

#[tokio::test]
async fn transfers_multiple_products_between_warehouses_and_links_movements() {
    let source = warehouse("WH-SRC");
    let destination = warehouse("WH-DST");
    let source_id = source.id();
    let destination_id = destination.id();
    let first_id = Uuid::new_v4();
    let second_id = Uuid::new_v4();
    let stocks = FakeWarehouseStockRepository::with(vec![
        stock(source_id, first_id, "10"),
        stock(source_id, second_id, "5"),
    ]);
    let movements = FakeStockMovementRepository::new();
    let catalog = FakeStockCatalogGateway::new();
    catalog.add_simple(first_id, "P-1", "Product one");
    catalog.add_simple(second_id, "P-2", "Product two");
    let use_case = TransferStockUseCase::new(
        FakeWarehouseRepository::with(vec![source, destination]),
        stocks.clone(),
        movements.clone(),
        catalog,
    );

    let responses = use_case
        .execute(
            source_id,
            request(
                Some(&destination_id.to_string()),
                vec![
                    item(Some(&first_id.to_string()), Some("4")),
                    item(Some(&second_id.to_string()), Some("2")),
                ],
                Some("Move batch"),
            ),
        )
        .await
        .expect("transfer");

    assert_eq!(responses.len(), 4);
    assert_eq!(responses[0].movement_type, MovementType::TransferOut);
    assert_eq!(responses[0].quantity, 4.0);
    assert_eq!(responses[0].new_stock, 6.0);
    assert_eq!(responses[1].movement_type, MovementType::TransferIn);
    assert_eq!(responses[1].quantity, 4.0);
    assert_eq!(responses[1].new_stock, 4.0);
    assert_eq!(responses[1].origin_movement_id, Some(responses[0].id));
    assert_eq!(responses[2].movement_type, MovementType::TransferOut);
    assert_eq!(responses[2].quantity, 2.0);
    assert_eq!(responses[2].new_stock, 3.0);
    assert_eq!(responses[3].movement_type, MovementType::TransferIn);
    assert_eq!(responses[3].quantity, 2.0);
    assert_eq!(responses[3].new_stock, 2.0);
    assert_eq!(responses[3].origin_movement_id, Some(responses[2].id));
    assert_eq!(responses[0].reference_type, Some(ReferenceType::Transfer));
    assert_eq!(responses[1].reference_type, Some(ReferenceType::Transfer));
    assert_eq!(responses[0].notes.as_deref(), Some("Move batch"));

    let stored = stocks.stored();
    assert_eq!(
        stored
            .iter()
            .find(|s| s.warehouse_id() == source_id && s.product_id() == first_id)
            .map(|s| s.quantity()),
        Some(dec("6"))
    );
    assert_eq!(
        stored
            .iter()
            .find(|s| s.warehouse_id() == destination_id && s.product_id() == first_id)
            .map(|s| s.quantity()),
        Some(dec("4"))
    );
    assert_eq!(
        stored
            .iter()
            .find(|s| s.warehouse_id() == source_id && s.product_id() == second_id)
            .map(|s| s.quantity()),
        Some(dec("3"))
    );
    assert_eq!(
        stored
            .iter()
            .find(|s| s.warehouse_id() == destination_id && s.product_id() == second_id)
            .map(|s| s.quantity()),
        Some(dec("2"))
    );
    assert_eq!(movements.stored().len(), 4);
}

#[tokio::test]
async fn transfer_to_same_warehouse_keeps_stock_unchanged() {
    let source = warehouse("WH-SAME");
    let source_id = source.id();
    let product_id = Uuid::new_v4();
    let stocks = FakeWarehouseStockRepository::with(vec![stock(source_id, product_id, "10")]);
    let catalog = FakeStockCatalogGateway::new();
    catalog.add_simple(product_id, "P-1", "Product");
    let use_case = TransferStockUseCase::new(
        FakeWarehouseRepository::with(vec![source]),
        stocks.clone(),
        FakeStockMovementRepository::new(),
        catalog,
    );

    let responses = use_case
        .execute(
            source_id,
            request(
                Some(&source_id.to_string()),
                vec![item(Some(&product_id.to_string()), Some("3"))],
                None,
            ),
        )
        .await
        .expect("same warehouse transfer");
    assert_eq!(responses.len(), 2);
    assert_eq!(stocks.stored()[0].quantity(), dec("10"));
}

#[tokio::test]
async fn rejects_invalid_transfer_requests() {
    let source = warehouse("WH-SRC");
    let destination = warehouse("WH-DST");
    let source_id = source.id();
    let destination_id = destination.id();
    let product_id = Uuid::new_v4();
    let catalog = FakeStockCatalogGateway::new();
    catalog.add_simple(product_id, "P-1", "Product");

    let use_case = TransferStockUseCase::new(
        FakeWarehouseRepository::with(vec![warehouse("WH-SRC"), warehouse("WH-DST")]),
        FakeWarehouseStockRepository::new(),
        FakeStockMovementRepository::new(),
        catalog.clone(),
    );

    let error = use_case
        .execute(
            source_id,
            request(Some(&destination_id.to_string()), Vec::new(), None),
        )
        .await
        .expect_err("empty items");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(
            source_id,
            request(None, vec![item(Some(&product_id.to_string()), Some("1"))], None),
        )
        .await
        .expect_err("missing destination");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(
            source_id,
            request(
                Some(&destination_id.to_string()),
                vec![item(None, Some("1"))],
                None,
            ),
        )
        .await
        .expect_err("missing product");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(
            source_id,
            request(
                Some(&destination_id.to_string()),
                vec![item(Some(&product_id.to_string()), None)],
                None,
            ),
        )
        .await
        .expect_err("missing quantity");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(
            source_id,
            request(
                Some(&destination_id.to_string()),
                vec![item(Some(&product_id.to_string()), Some("0"))],
                None,
            ),
        )
        .await
        .expect_err("zero quantity");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(
            source_id,
            request(
                Some(&destination_id.to_string()),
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
    let error = use_case
        .execute(
            source_id,
            request(
                Some(&Uuid::new_v4().to_string()),
                vec![item(Some(&product_id.to_string()), Some("1"))],
                None,
            ),
        )
        .await
        .expect_err("missing destination warehouse");
    assert!(matches!(error, StockError::WarehouseNotFound(_)));
    let error = use_case
        .execute(
            Uuid::new_v4(),
            request(
                Some(&destination_id.to_string()),
                vec![item(Some(&product_id.to_string()), Some("1"))],
                None,
            ),
        )
        .await
        .expect_err("missing source warehouse");
    assert!(matches!(error, StockError::WarehouseNotFound(_)));

    let mut inactive = warehouse("WH-INACTIVE");
    inactive.deactivate();
    let inactive_id = inactive.id();
    let error = TransferStockUseCase::new(
        FakeWarehouseRepository::with(vec![inactive]),
        FakeWarehouseStockRepository::new(),
        FakeStockMovementRepository::new(),
        catalog.clone(),
    )
    .execute(
        inactive_id,
        request(
            Some(&destination_id.to_string()),
            vec![item(Some(&product_id.to_string()), Some("1"))],
            None,
        ),
    )
    .await
    .expect_err("inactive source");
    assert!(matches!(error, StockError::WarehouseNotActive(_)));

    let stocks = FakeWarehouseStockRepository::with(vec![stock(source_id, product_id, "2")]);
    let error = TransferStockUseCase::new(
        FakeWarehouseRepository::with(vec![warehouse("WH-SRC"), warehouse("WH-DST")]),
        stocks,
        FakeStockMovementRepository::new(),
        catalog,
    )
    .execute(
        source_id,
        request(
            Some(&destination_id.to_string()),
            vec![item(Some(&product_id.to_string()), Some("3"))],
            None,
        ),
    )
    .await
    .expect_err("insufficient stock");
    assert!(matches!(error, StockError::InsufficientStock { .. }));
}
