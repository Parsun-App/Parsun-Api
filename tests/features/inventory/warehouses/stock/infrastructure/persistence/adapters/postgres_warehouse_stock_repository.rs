use app::features::inventory::warehouses::stock::domain::entity::warehouse_stock::WarehouseStock;
use app::features::inventory::warehouses::stock::domain::repository::warehouse_stock_repository::WarehouseStockRepository;
use app::features::inventory::warehouses::stock::infrastructure::persistence::adapters::postgres_warehouse_stock_repository::PostgresWarehouseStockRepository;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::fixtures::{create_category, unique_name};
use crate::warehouses::{create_product_fixture, create_test_product, create_warehouse_fixture};

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

#[laravel::test]
async fn saves_reads_updates_and_finds_or_creates_stock(app: Application) {
    let repository = PostgresWarehouseStockRepository::new();
    let warehouse_id =
        create_warehouse_fixture(&app, &unique_name("StockWH").replace(' ', "-"), "Stock Warehouse").await;
    let product_id = create_test_product(&app, "Stock").await;
    let warehouse = app
        .get(&format!("/api/warehouses/{warehouse_id}"))
        .token(crate::support::auth::admin_token())
        .await;
    warehouse.assert_ok();
    assert!(
        !repository
            .exists_by_warehouse_id_and_product_id(warehouse_id, product_id)
            .await
            .expect("exists")
    );

    let created = repository
        .find_or_create_by_warehouse_id_and_product_id_for_update(warehouse_id, product_id)
        .await
        .expect("create");
    assert_eq!(created.warehouse_id(), warehouse_id);
    assert_eq!(created.product_id(), product_id);
    assert_eq!(created.quantity(), dec("0"));
    assert!(
        repository
            .exists_by_warehouse_id_and_product_id(warehouse_id, product_id)
            .await
            .expect("exists")
    );

    let again = repository
        .find_or_create_by_warehouse_id_and_product_id_for_update(warehouse_id, product_id)
        .await
        .expect("idempotent");
    assert_eq!(again.id(), created.id());

    let mut stock = repository
        .find_by_warehouse_id_and_product_id_for_update(warehouse_id, product_id)
        .await
        .expect("find")
        .expect("exists");
    stock.add_stock(dec("7")).expect("add");
    stock.set_minimum_stock(dec("2")).expect("minimum");
    let saved = repository.save(&stock).await.expect("update");
    assert_eq!(saved.quantity(), dec("7"));
    assert_eq!(saved.minimum_stock(), dec("2"));

    let fresh = repository
        .find_by_warehouse_id_and_product_id_for_update(warehouse_id, product_id)
        .await
        .expect("find")
        .expect("exists");
    assert_eq!(fresh.quantity(), dec("7"));
    assert_eq!(fresh.minimum_stock(), dec("2"));
}

#[laravel::test]
async fn pages_stock_with_product_information(app: Application) {
    let repository = PostgresWarehouseStockRepository::new();
    let warehouse_id = create_warehouse_fixture(&app, &unique_name("PageWH").replace(' ', "-"), "Page Warehouse").await;
    let category_id = create_category(&app, &unique_name("Page Cat")).await;
    let code = unique_name("PAGE").replace(' ', "-").to_uppercase();
    let name = unique_name("Paged Product");
    let product_id = create_product_fixture(&app, category_id, &code, &name).await;
    let second_id = create_test_product(&app, "PageSecond").await;

    for id in [product_id, second_id] {
        let mut stock = repository
            .find_or_create_by_warehouse_id_and_product_id_for_update(warehouse_id, id)
            .await
            .expect("create");
        stock.add_stock(dec("4")).expect("add");
        repository.save(&stock).await.expect("save");
    }

    let (entries, total) = repository
        .find_by_warehouse_id_paged(warehouse_id, 0, 10)
        .await
        .expect("page");
    assert_eq!(total, 2);
    assert_eq!(entries.len(), 2);
    let entry = entries
        .iter()
        .find(|entry| entry.stock.product_id() == product_id)
        .expect("product entry");
    assert_eq!(entry.product_code, code);
    assert_eq!(entry.product_name, name);
    assert!(!entry.composite);

    let (page_two, total) = repository
        .find_by_warehouse_id_paged(warehouse_id, 1, 1)
        .await
        .expect("second page");
    assert_eq!(total, 2);
    assert_eq!(page_two.len(), 1);
    let _ = Uuid::new_v4();
}
