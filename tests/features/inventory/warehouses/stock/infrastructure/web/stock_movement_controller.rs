use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_token;
use crate::support::fixtures::unique_name;
use crate::warehouses::{create_test_product, create_warehouse_fixture};

async fn new_warehouse(app: &Application) -> Uuid {
    create_warehouse_fixture(
        app,
        &unique_name("MovWebWH").replace(' ', "-"),
        &unique_name("Movement Web Warehouse"),
    )
    .await
}

async fn enter(app: &Application, warehouse_id: Uuid, product_id: Uuid, quantity: i64) {
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "quantity": quantity }] }))
        .await
        .assert_created();
}

#[laravel::test]
async fn movement_endpoints_require_authentication(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/warehouses/movements").await.assert_unauthorized();
    app.get(&format!("/api/warehouses/{id}/movements"))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn lists_movements_for_a_warehouse_with_filters(app: Application) {
    let warehouse_id = new_warehouse(&app).await;
    let product_a = create_test_product(&app, "MovWebA").await;
    let product_b = create_test_product(&app, "MovWebB").await;
    enter(&app, warehouse_id, product_a, 10).await;
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/exit"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_b.to_string(), "quantity": 1 }] }))
        .await
        .assert_not_found();
    enter(&app, warehouse_id, product_b, 5).await;
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/exit"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_b.to_string(), "quantity": 2 }] }))
        .await
        .assert_created();

    let response = app
        .get(&format!("/api/warehouses/{warehouse_id}/movements?page=0&size=10"))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_json_path("totalElements", 3)
        .assert_json_count_at("content", 3);

    let response = app
        .get(&format!(
            "/api/warehouses/{warehouse_id}/movements?productId={product_a}&movementType=ENTRY"
        ))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.productId", product_a.to_string())
        .assert_json_path("content.0.movementType", "ENTRY")
        .assert_json_path_where::<String>("content.0.productCode", |code| !code.is_empty());

    let response = app
        .get(&format!(
            "/api/warehouses/{warehouse_id}/movements?movementType=exit&page=0&size=1"
        ))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.movementType", "EXIT")
        .assert_json_path("content.0.newStock", 3.0);

    app.get(&format!(
        "/api/warehouses/{warehouse_id}/movements?productId=not-a-uuid"
    ))
    .token(admin_token())
    .await
    .assert_bad_request();
    app.get(&format!(
        "/api/warehouses/{warehouse_id}/movements?movementType=UNKNOWN"
    ))
    .token(admin_token())
    .await
    .assert_bad_request();
    app.get("/api/warehouses/not-a-uuid/movements")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get(&format!("/api/warehouses/{}/movements", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
}

#[laravel::test]
async fn global_movements_support_filters_pagination_and_grouping(app: Application) {
    let warehouse_id = new_warehouse(&app).await;
    let product_id = create_test_product(&app, "MovGlobal").await;
    enter(&app, warehouse_id, product_id, 10).await;
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/adjustment"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "adjustment": -4 }] }))
        .await
        .assert_created();

    let response = app
        .get(&format!(
            "/api/warehouses/movements?warehouseId={warehouse_id}&page=0&size=10"
        ))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_json_path("groupBy", "NONE")
        .assert_json_path("summary.movementCount", 2)
        .assert_json_path("summary.productCount", 1)
        .assert_json_path("summary.warehouseCount", 1)
        .assert_json_path("summary.entryQuantity", 10.0)
        .assert_json_path("summary.exitQuantity", 4.0)
        .assert_json_path("summary.netQuantity", 6.0)
        .assert_json_count_at("movements.content", 2)
        .assert_json_path("groups", json!(null));

    let filtered = app
        .get(&format!(
            "/api/warehouses/movements?movementType=ADJUSTMENT&productId={product_id}"
        ))
        .token(admin_token())
        .await;
    filtered
        .assert_ok()
        .assert_json_path("summary.movementCount", 1)
        .assert_json_path("movements.content.0.movementType", "ADJUSTMENT");

    let multi_filtered = app
        .get(&format!(
            "/api/warehouses/movements?movementType=ENTRY,ADJUSTMENT&productId={product_id}"
        ))
        .token(admin_token())
        .await;
    multi_filtered
        .assert_ok()
        .assert_json_path("summary.movementCount", 2)
        .assert_json_count_at("movements.content", 2);

    let grouped = app
        .get("/api/warehouses/movements?groupBy=PRODUCT")
        .token(admin_token())
        .await;
    grouped
        .assert_ok()
        .assert_json_path("groupBy", "PRODUCT")
        .assert_json_path("groups.totalElements", 1)
        .assert_json_count_at("groups.content", 1)
        .assert_json_path("movements", json!(null))
        .assert_json_path_where::<String>("groups.content.0.productCode", |code| !code.is_empty())
        .assert_json_path("groups.content.0.entryQuantity", 10.0)
        .assert_json_path("groups.content.0.exitQuantity", 4.0)
        .assert_json_path("groups.content.0.netQuantity", 6.0);

    for group_by in ["WAREHOUSE", "MOVEMENT_TYPE"] {
        app.get(&format!("/api/warehouses/movements?groupBy={group_by}"))
            .token(admin_token())
            .await
            .assert_ok()
            .assert_json_path("groupBy", group_by)
            .assert_json_path("movements", json!(null))
            .assert_json_path("groups.totalElements", if group_by == "WAREHOUSE" { 1 } else { 2 });
    }

    app.get("/api/warehouses/movements?groupBy=INVALID")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/warehouses/movements?warehouseId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/warehouses/movements?productId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/warehouses/movements?categoryId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/warehouses/movements?movementType=INVALID")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/warehouses/movements?page=abc")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/warehouses/movements?page=-1")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/warehouses/movements?size=0")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/warehouses/movements?size=201")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get(&format!("/api/warehouses/movements?search={}", "x".repeat(201)))
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get(&format!("/api/warehouses/movements?warehouseId={}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
}

#[laravel::test]
async fn positive_adjustments_count_as_entries_in_movement_summary(app: Application) {
    let warehouse_id = new_warehouse(&app).await;
    let product_id = create_test_product(&app, "MovPosAdj").await;
    enter(&app, warehouse_id, product_id, 10).await;
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/adjustment"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "adjustment": 4 }] }))
        .await
        .assert_created();

    app.get(&format!(
        "/api/warehouses/movements?warehouseId={warehouse_id}&movementType=ADJUSTMENT"
    ))
    .token(admin_token())
    .await
    .assert_ok()
    .assert_json_path("summary.movementCount", 1)
    .assert_json_path("summary.entryQuantity", 4.0)
    .assert_json_path("summary.exitQuantity", 0.0)
    .assert_json_path("summary.netQuantity", 4.0);
}
