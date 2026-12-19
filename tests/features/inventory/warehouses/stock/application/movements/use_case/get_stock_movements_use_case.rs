use std::sync::{Arc, Mutex};

use app::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;
use app::features::inventory::warehouses::stock::application::exceptions::StockError;
use app::features::inventory::warehouses::stock::application::movements::model::stock_movement_filter::StockMovementFilter;
use app::features::inventory::warehouses::stock::application::movements::model::stock_movement_group_by::StockMovementGroupBy;
use app::features::inventory::warehouses::stock::application::movements::response::stock_movements_response::{
    StockMovementsResponse, StockMovementsSummary,
};
use app::features::inventory::warehouses::stock::application::movements::use_case::get_stock_movements_use_case::GetStockMovementsUseCase;
use app::features::inventory::warehouses::stock::application::ports::out::stock_movement_query_gateway::StockMovementQueryGateway;
use app::features::inventory::warehouses::stock::domain::entity::stock_movement::StockMovement;
use app::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use laravel::numeric::Decimal;
use uuid::Uuid;

use app::shared::dto::PageResponse;

use crate::warehouses::management::domain::repository::warehouse_repository::FakeWarehouseRepository;
use crate::warehouses::stock::application::ports::out::stock_catalog_gateway::FakeStockCatalogGateway;
use crate::warehouses::stock::domain::repository::stock_movement_repository::FakeStockMovementRepository;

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

fn movement(warehouse_id: Uuid, product_id: Uuid, kind: MovementType) -> StockMovement {
    StockMovement::create(
        warehouse_id,
        product_id,
        kind,
        dec("5"),
        dec("0"),
        dec("5"),
        None,
        None,
        None,
    )
}

#[derive(Clone)]
struct FakeQueryGateway {
    calls: Arc<Mutex<Vec<String>>>,
    fail: bool,
}

impl StockMovementQueryGateway for FakeQueryGateway {
    async fn search(&self, filter: &StockMovementFilter) -> Result<StockMovementsResponse, StockError> {
        self.calls
            .lock()
            .expect("lock")
            .push(format!("{:?}", filter.movement_types));
        if self.fail {
            return Err(StockError::Infrastructure("query failed".into()));
        }
        Ok(StockMovementsResponse::ungrouped(
            StockMovementsSummary {
                movement_count: 0,
                product_count: 0,
                warehouse_count: 0,
                entry_quantity: 0.0,
                exit_quantity: 0.0,
                net_quantity: 0.0,
            },
            Vec::new(),
            Vec::new(),
            PageResponse::new(Vec::new(), 0, 20, 0),
        ))
    }
}

#[tokio::test]
async fn returns_paged_movements_enriched_with_product_and_make_warehouse() {
    let warehouse = make_warehouse();
    let warehouse_id = warehouse.id();
    let product_id = Uuid::new_v4();
    let missing_product = Uuid::new_v4();
    let movements = FakeStockMovementRepository::with(vec![
        movement(warehouse_id, product_id, MovementType::Entry),
        movement(warehouse_id, missing_product, MovementType::Exit),
    ]);
    let catalog = FakeStockCatalogGateway::new();
    catalog.add_simple(product_id, "P-1", "Product");
    let use_case = GetStockMovementsUseCase::new(
        FakeWarehouseRepository::with(vec![warehouse]),
        movements.clone(),
        catalog,
        FakeQueryGateway {
            calls: Arc::new(Mutex::new(Vec::new())),
            fail: false,
        },
    );

    let response = use_case
        .execute(warehouse_id, None, None, -1, 0)
        .await
        .expect("movements");
    assert_eq!(response.total_elements, 2);
    assert_eq!(response.size, 20);
    assert_eq!(response.number, 0);
    assert_eq!(response.content[0].product_code, "P-1");
    assert_eq!(response.content[0].warehouse_name.as_deref(), Some("Main"));
    assert_eq!(response.content[1].product_code, "UNKNOWN");
    assert_eq!(response.content[1].product_name, "Unknown");
    assert_eq!(movements.paged_calls(), vec![(warehouse_id, None, None, 0, 20)]);

    let response = use_case
        .execute(warehouse_id, Some(product_id), Some(MovementType::Entry), 0, 1)
        .await
        .expect("filtered");
    assert_eq!(response.total_elements, 1);
    assert_eq!(response.content[0].product_id, product_id);
}

#[tokio::test]
async fn rejects_missing_warehouse_for_paged_and_filter_queries() {
    let missing = Uuid::new_v4();
    let use_case = GetStockMovementsUseCase::new(
        FakeWarehouseRepository::new(),
        FakeStockMovementRepository::new(),
        FakeStockCatalogGateway::new(),
        FakeQueryGateway {
            calls: Arc::new(Mutex::new(Vec::new())),
            fail: false,
        },
    );
    let error = use_case
        .execute(missing, None, None, 0, 20)
        .await
        .expect_err("missing warehouse");
    assert!(matches!(error, StockError::WarehouseNotFound(id) if id == missing));

    let filter = StockMovementFilter::new(
        vec![missing],
        vec![],
        vec![],
        vec![],
        None,
        0,
        20,
        StockMovementGroupBy::None,
    )
    .expect("filter");
    let error = use_case
        .execute_filter(filter)
        .await
        .expect_err("missing filter warehouse");
    assert!(matches!(error, StockError::WarehouseNotFound(id) if id == missing));
}

#[tokio::test]
async fn delegates_filter_to_query_gateway_and_propagates_errors() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let use_case = GetStockMovementsUseCase::new(
        FakeWarehouseRepository::new(),
        FakeStockMovementRepository::new(),
        FakeStockCatalogGateway::new(),
        FakeQueryGateway {
            calls: calls.clone(),
            fail: false,
        },
    );
    let filter = StockMovementFilter::new(
        vec![],
        vec![],
        vec![],
        vec![MovementType::Entry],
        None,
        0,
        20,
        StockMovementGroupBy::Product,
    )
    .expect("filter");
    let response = use_case.execute_filter(filter).await.expect("response");
    assert!(response.movements.is_some());
    assert_eq!(calls.lock().expect("lock").len(), 1);

    let use_case = GetStockMovementsUseCase::new(
        FakeWarehouseRepository::new(),
        FakeStockMovementRepository::new(),
        FakeStockCatalogGateway::new(),
        FakeQueryGateway {
            calls: Arc::new(Mutex::new(Vec::new())),
            fail: true,
        },
    );
    let filter =
        StockMovementFilter::new(vec![], vec![], vec![], vec![], None, 0, 20, StockMovementGroupBy::None)
            .expect("filter");
    let error = use_case.execute_filter(filter).await.expect_err("error");
    assert!(matches!(error, StockError::Infrastructure(_)));
}
