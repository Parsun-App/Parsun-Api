use app::features::inventory::warehouses::stock::domain::entity::stock_movement::StockMovement;
use app::features::inventory::warehouses::stock::domain::repository::stock_movement_repository::StockMovementRepository;
use app::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use app::features::inventory::warehouses::stock::domain::valueobjects::reference_type::ReferenceType;
use app::features::inventory::warehouses::stock::infrastructure::persistence::adapters::postgres_stock_movement_repository::PostgresStockMovementRepository;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::fixtures::unique_name;
use crate::warehouses::{create_test_product, create_warehouse_fixture};

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

#[laravel::test]
async fn saves_and_pages_movements_with_filters(app: Application) {
    let repository = PostgresStockMovementRepository::new();
    let warehouse_id =
        create_warehouse_fixture(&app, &unique_name("MovWH").replace(' ', "-"), "Movement Warehouse").await;
    let product_a = create_test_product(&app, "MovA").await;
    let product_b = create_test_product(&app, "MovB").await;

    let entry = StockMovement::create_with_reference(
        warehouse_id,
        product_a,
        MovementType::Entry,
        dec("10"),
        dec("0"),
        dec("10"),
        None,
        None,
        Some(ReferenceType::Manual),
        None,
        None,
        Some("entry note".into()),
    );
    let saved = repository.save(&entry).await.expect("save entry");
    assert_eq!(saved.id(), entry.id());
    assert!(!saved.created_at().is_empty());

    let exit = StockMovement::create(
        warehouse_id,
        product_b,
        MovementType::Exit,
        dec("3"),
        dec("5"),
        dec("2"),
        None,
        None,
        Some("exit note".into()),
    );
    repository.save(&exit).await.expect("save exit");

    let (all, total) = repository
        .find_paged(warehouse_id, None, None, 0, 10)
        .await
        .expect("all");
    assert_eq!(total, 2);
    assert_eq!(all.len(), 2);

    let (by_product, total) = repository
        .find_paged(warehouse_id, Some(product_a), None, 0, 10)
        .await
        .expect("by product");
    assert_eq!(total, 1);
    assert_eq!(by_product[0].product_id(), product_a);
    assert_eq!(by_product[0].reference_type(), Some(ReferenceType::Manual));
    assert_eq!(by_product[0].notes(), Some("entry note"));

    let (by_type, total) = repository
        .find_paged(warehouse_id, None, Some(MovementType::Exit), 0, 10)
        .await
        .expect("by type");
    assert_eq!(total, 1);
    assert_eq!(by_type[0].product_id(), product_b);
    assert_eq!(by_type[0].movement_type(), MovementType::Exit);

    let (paged, total) = repository
        .find_paged(warehouse_id, None, None, 1, 1)
        .await
        .expect("page");
    assert_eq!(total, 2);
    assert_eq!(paged.len(), 1);

    let (empty, total) = repository
        .find_paged(Uuid::new_v4(), None, None, 0, 10)
        .await
        .expect("other warehouse");
    assert_eq!(total, 0);
    assert!(empty.is_empty());
}
