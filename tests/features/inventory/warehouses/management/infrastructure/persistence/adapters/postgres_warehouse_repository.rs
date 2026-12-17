use app::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;
use app::features::inventory::warehouses::management::domain::repository::warehouse_repository::WarehouseRepository;
use app::features::inventory::warehouses::management::infrastructure::persistence::adapters::postgres_warehouse_repository::PostgresWarehouseRepository;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_token;
use crate::support::fixtures::{create_category, unique_name};
use crate::warehouses::{create_product_fixture, create_warehouse_fixture};

#[laravel::test]
async fn saves_finds_updates_and_checks_code(_app: Application) {
    let repository = PostgresWarehouseRepository::new();
    let code = unique_name("RepoWH").replace(' ', "-").to_uppercase();
    let mut warehouse = Warehouse::create(
        &code,
        "Initial Warehouse",
        Some("Calle 1".into()),
        Some("Distrito Capital".into()),
        Some("Caracas".into()),
        Some("1010".into()),
    )
    .expect("warehouse");

    let saved = repository.save(&warehouse).await.expect("insert");
    assert_eq!(saved.id(), warehouse.id());
    assert_eq!(saved.code(), code);
    assert!(saved.is_active());

    let found = repository
        .find_by_id(warehouse.id())
        .await
        .expect("find")
        .expect("persisted");
    assert_eq!(found.name(), "Initial Warehouse");
    assert_eq!(found.address(), Some("Calle 1"));
    assert!(repository.exists_by_code(&code.to_lowercase()).await.expect("exists"));

    warehouse
        .update(
            "Updated Warehouse",
            Some("Calle 2".into()),
            None,
            None,
            None,
            Some(false),
        )
        .expect("update");
    let updated = repository.save(&warehouse).await.expect("update");
    assert_eq!(updated.name(), "Updated Warehouse");
    assert_eq!(updated.address(), Some("Calle 2"));
    assert!(!updated.is_active());
}

#[laravel::test]
async fn lists_filters_orders_and_exposes_options(app: Application) {
    let repository = PostgresWarehouseRepository::new();
    let prefix = unique_name("WhList").replace(' ', "-");
    let warehouse_a = repository
        .save(
            &Warehouse::create(
                &format!("{prefix}-A"),
                &format!("{prefix} Alpha"),
                Some("Calle 1".into()),
                None,
                None,
                None,
            )
            .expect("a"),
        )
        .await
        .expect("save a");
    let warehouse_b = repository
        .save(
            &Warehouse::create(
                &format!("{prefix}-B"),
                &format!("{prefix} Beta"),
                Some("Calle 1".into()),
                None,
                None,
                None,
            )
            .expect("b"),
        )
        .await
        .expect("save b");
    let warehouse_c = repository
        .save(&{
            let mut warehouse = Warehouse::create(
                &format!("{prefix}-C"),
                &format!("{prefix} Gamma"),
                Some("Calle 1".into()),
                None,
                None,
                None,
            )
            .expect("c");
            warehouse.deactivate();
            warehouse
        })
        .await
        .expect("save c");

    let (rows, total) = repository
        .list(Some(&prefix), Some(true), false, 0, 1, "w.name DESC")
        .await
        .expect("list");
    assert_eq!(total, 2);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0.name(), format!("{prefix} Beta"));
    assert!(rows[0].1);

    let (all, all_total) = repository
        .list(Some(&prefix), None, false, 0, 10, "w.code ASC")
        .await
        .expect("all");
    assert_eq!(all_total, 3);
    assert_eq!(all[0].0.code(), format!("{prefix}-A").to_uppercase());

    let (deletable, deletable_total) = repository
        .list(Some(&prefix), None, true, 0, 10, "w.name ASC")
        .await
        .expect("delete only");
    assert_eq!(deletable_total, 3);
    assert!(deletable.iter().all(|(_, is_deletable)| *is_deletable));

    let options = repository.options(Some(false)).await.expect("options");
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].0, warehouse_c.id());
    let active_options = repository.options(Some(true)).await.expect("active options");
    assert!(active_options.iter().any(|(id, _)| *id == warehouse_a.id()));
    assert!(active_options.iter().any(|(id, _)| *id == warehouse_b.id()));
    assert!(!active_options.iter().any(|(id, _)| *id == warehouse_c.id()));
}

#[laravel::test]
async fn detects_associated_records_after_stock_entry(app: Application) {
    let repository = PostgresWarehouseRepository::new();
    let warehouse_id = create_warehouse_fixture(&app, &unique_name("AssocWH").replace(' ', "-"), "Associated").await;
    assert!(
        !repository
            .has_associated_records(warehouse_id)
            .await
            .expect("no records")
    );

    let category_id = create_category(&app, &unique_name("Assoc Cat")).await;
    let product_id = create_product_fixture(
        &app,
        category_id,
        &unique_name("ASSOCSKU").replace(' ', "-"),
        &unique_name("Associated Product"),
    )
    .await;
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({
            "items": [{ "productId": product_id.to_string(), "quantity": 2 }]
        }))
        .await
        .assert_created();

    assert!(
        repository
            .has_associated_records(warehouse_id)
            .await
            .expect("has records")
    );
    let (rows, total) = repository
        .list(Some("Assoc"), None, true, 0, 10, "w.name ASC")
        .await
        .expect("delete list");
    assert_eq!(total, 0);
    assert!(rows.is_empty());
    let _ = Uuid::new_v4();
}
