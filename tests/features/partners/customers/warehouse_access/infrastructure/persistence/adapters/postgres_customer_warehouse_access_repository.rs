use app::features::partners::customers::warehouse_access::domain::entity::customer_warehouse_access::CustomerWarehouseAccess;
use app::features::partners::customers::warehouse_access::domain::repository::customer_warehouse_access_repository::CustomerWarehouseAccessRepository;
use app::features::partners::customers::warehouse_access::infrastructure::persistence::adapters::postgres_customer_warehouse_access_repository::PostgresCustomerWarehouseAccessRepository;
use laravel::db;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_id;

async fn insert_customer() -> Uuid {
    let id = Uuid::new_v4();
    let code: i64 = db::query!("SELECT COALESCE(MAX(code), 0) + 1 FROM customers")
        .scalar::<i64>()
        .await
        .expect("code")
        .unwrap_or(1);
    let n = (Uuid::new_v4().as_u128() % 100_000_000) as u32;
    let rif = format!("J-{n:08}-{}", n % 10);
    db::query!(
        "INSERT INTO customers (id, code, legal_name, type, rif, alias, credit_days, credit_limit, notes, active, portal_access, created_at, updated_at) \
         VALUES ({id}, {code}, 'Access Corp', 'BUSINESS', {rif}, 'Access', 0, 0, 'Test', true, false, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await
    .expect("customer");
    id
}

async fn insert_warehouse(name: &str) -> Uuid {
    let id = Uuid::new_v4();
    let code = format!("W-{}", Uuid::new_v4().simple());
    let name = name.to_owned();
    db::query!("INSERT INTO warehouses (id, code, name, address) VALUES ({id}, {code}, {name}, 'Street')")
        .insert()
        .await
        .expect("warehouse");
    id
}

#[laravel::test]
async fn saves_reads_and_deletes_access(_app: Application) {
    let repo = PostgresCustomerWarehouseAccessRepository::new();
    let customer_id = insert_customer().await;
    let warehouse_id = insert_warehouse("Main").await;
    let granted_by = admin_id();
    let access = CustomerWarehouseAccess::create(customer_id, warehouse_id, granted_by);

    let saved = repo.save(&access).await.expect("saved");
    assert_eq!(saved.id, access.id);
    assert!(!saved.granted_at.is_empty());
    assert!(repo.exists(customer_id, warehouse_id).await.expect("exists"));

    let found = repo
        .find_by_customer_and_warehouse(customer_id, warehouse_id)
        .await
        .expect("query")
        .expect("found");
    assert_eq!(found.id, access.id);
    assert_eq!(repo.find_by_customer(customer_id).await.expect("list").len(), 1);

    let warehouse = repo
        .find_warehouse(warehouse_id)
        .await
        .expect("query")
        .expect("warehouse");
    assert_eq!(warehouse.name, "Main");
    assert!(repo.find_warehouse(Uuid::new_v4()).await.expect("query").is_none());

    repo.delete(&found).await.expect("deleted");
    assert!(!repo.exists(customer_id, warehouse_id).await.expect("exists"));
    assert!(repo.find_by_customer(customer_id).await.expect("list").is_empty());
}
