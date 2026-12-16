use laravel::db;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_token;

async fn insert_warehouse(name: &str) -> Uuid {
    let id = Uuid::new_v4();
    let code = format!("W-{}", Uuid::new_v4().simple());
    let name = name.to_owned();
    db::query!("INSERT INTO warehouses (id, code, name, address) VALUES ({id}, {code}, {name}, 'Main Street')")
        .insert()
        .await
        .expect("warehouse");
    id
}

async fn insert_customer_with_access(warehouse_id: Uuid) -> Uuid {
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
    let access_id = Uuid::new_v4();
    let granted_by = crate::support::auth::admin_id();
    db::query!(
        "INSERT INTO customer_warehouse_access (id, customer_id, warehouse_id, granted_by) VALUES ({access_id}, {id}, {warehouse_id}, {granted_by})"
    )
    .insert()
    .await
    .expect("access");
    id
}

#[laravel::test]
async fn requires_authentication_for_warehouse_endpoints(app: Application) {
    let customer_id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    app.get(&format!("/api/customers/{customer_id}/warehouses"))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/customers/{customer_id}/warehouses/{warehouse_id}"))
        .await
        .assert_unauthorized();
    app.delete(&format!("/api/customers/{customer_id}/warehouses/{warehouse_id}"))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn lists_customer_warehouses_and_handles_errors(app: Application) {
    let warehouse_id = insert_warehouse("List WH").await;
    let customer_id = insert_customer_with_access(warehouse_id).await;

    app.get(&format!("/api/customers/{customer_id}/warehouses"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("0.customerId", customer_id.to_string())
        .assert_json_path("0.warehouseId", warehouse_id.to_string())
        .assert_json_path("0.warehouseName", "List WH");

    app.get(&format!("/api/customers/{}/warehouses", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get("/api/customers/not-a-uuid/warehouses")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn grants_and_revokes_warehouse_access(app: Application) {
    let first_wh = insert_warehouse("First WH").await;
    let second_wh = insert_warehouse("Second WH").await;
    let customer_id = insert_customer_with_access(first_wh).await;

    app.post(&format!("/api/customers/{customer_id}/warehouses/{second_wh}"))
        .token(admin_token())
        .await
        .assert_created()
        .assert_json_path("warehouseName", "Second WH");
    app.assert_database_has(
        "customer_warehouse_access",
        json!({
            "customer_id": customer_id.to_string(), "warehouse_id": second_wh.to_string()
        }),
    )
    .await;

    app.post(&format!("/api/customers/{customer_id}/warehouses/{second_wh}"))
        .token(admin_token())
        .await
        .assert_status(409);

    app.get(&format!("/api/customers/{customer_id}/warehouses"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_count(2);

    app.delete(&format!("/api/customers/{customer_id}/warehouses/{second_wh}"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.assert_database_missing(
        "customer_warehouse_access",
        json!({
            "customer_id": customer_id.to_string(), "warehouse_id": second_wh.to_string()
        }),
    )
    .await;

    app.delete(&format!("/api/customers/{customer_id}/warehouses/{second_wh}"))
        .token(admin_token())
        .await
        .assert_not_found();
}

#[laravel::test]
async fn rejects_missing_customer_warehouse_and_invalid_ids(app: Application) {
    let warehouse_id = insert_warehouse("Missing WH").await;
    let customer_id = insert_customer_with_access(warehouse_id).await;

    app.post(&format!("/api/customers/{}/warehouses/{warehouse_id}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.post(&format!("/api/customers/{customer_id}/warehouses/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.post(&format!("/api/customers/not-a-uuid/warehouses/{warehouse_id}"))
        .token(admin_token())
        .await
        .assert_bad_request();
    app.post(&format!("/api/customers/{customer_id}/warehouses/not-a-uuid"))
        .token(admin_token())
        .await
        .assert_bad_request();
    app.delete(&format!("/api/customers/not-a-uuid/warehouses/{warehouse_id}"))
        .token(admin_token())
        .await
        .assert_bad_request();
}
