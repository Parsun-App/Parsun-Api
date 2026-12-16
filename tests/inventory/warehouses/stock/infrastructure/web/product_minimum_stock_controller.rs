use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_token;
use crate::support::fixtures::unique_name;
use crate::warehouses::{create_test_product, create_warehouse_fixture};

async fn new_warehouse(app: &Application) -> Uuid {
    create_warehouse_fixture(
        app,
        &unique_name("MinWH").replace(' ', "-"),
        &unique_name("Minimum Warehouse"),
    )
    .await
}

#[laravel::test]
async fn minimum_stock_endpoint_requires_authentication(app: Application) {
    app.put(&format!("/api/products/{}/stock/minimums", Uuid::new_v4()))
        .json(json!({ "items": [] }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn updates_minimum_stock_for_warehouses(app: Application) {
    let product_id = create_test_product(&app, "Min").await;
    let warehouse_a = new_warehouse(&app).await;
    let warehouse_b = new_warehouse(&app).await;

    app.put(&format!("/api/products/{product_id}/stock/minimums"))
        .token(admin_token())
        .json(json!({
            "items": [
                { "warehouseId": warehouse_a.to_string(), "minimumStock": 5 },
                { "warehouseId": warehouse_b.to_string(), "minimumStock": 2.5 }
            ]
        }))
        .await
        .assert_no_content();

    app.assert_database_has(
        "warehouse_stock",
        json!({
            "product_id": product_id.to_string(),
            "warehouse_id": warehouse_a.to_string(),
            "minimum_stock": 5,
            "quantity": 0
        }),
    )
    .await;
    app.assert_database_has(
        "warehouse_stock",
        json!({
            "product_id": product_id.to_string(),
            "warehouse_id": warehouse_b.to_string(),
            "minimum_stock": 2.5,
            "quantity": 0
        }),
    )
    .await;

    // Updating again preserves the quantity.
    app.post(&format!("/api/warehouses/{warehouse_a}/stock/entry"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "quantity": 9 }] }))
        .await
        .assert_created();
    app.put(&format!("/api/products/{product_id}/stock/minimums"))
        .token(admin_token())
        .json(json!({
            "items": [{ "warehouseId": warehouse_a.to_string(), "minimumStock": 4 }]
        }))
        .await
        .assert_no_content();
    app.assert_database_has(
        "warehouse_stock",
        json!({
            "product_id": product_id.to_string(),
            "warehouse_id": warehouse_a.to_string(),
            "minimum_stock": 4,
            "quantity": 9
        }),
    )
    .await;
}

#[laravel::test]
async fn rejects_invalid_minimum_stock_requests(app: Application) {
    let product_id = create_test_product(&app, "MinInvalid").await;
    let warehouse_id = new_warehouse(&app).await.to_string();

    app.put(&format!("/api/products/{product_id}/stock/minimums"))
        .token(admin_token())
        .json(json!({ "items": [] }))
        .await
        .assert_bad_request();
    app.put(&format!("/api/products/{product_id}/stock/minimums"))
        .token(admin_token())
        .json(json!({ "items": [{ "minimumStock": 1 }] }))
        .await
        .assert_bad_request();
    app.put(&format!("/api/products/{product_id}/stock/minimums"))
        .token(admin_token())
        .json(json!({ "items": [{ "warehouseId": "not-a-uuid", "minimumStock": 1 }] }))
        .await
        .assert_bad_request();
    app.put(&format!("/api/products/{product_id}/stock/minimums"))
        .token(admin_token())
        .json(json!({ "items": [{ "warehouseId": warehouse_id, "minimumStock": -1 }] }))
        .await
        .assert_bad_request();
    app.put(&format!("/api/products/{product_id}/stock/minimums"))
        .token(admin_token())
        .json(json!({ "items": [{ "warehouseId": warehouse_id }] }))
        .await
        .assert_bad_request();
    app.put("/api/products/not-a-uuid/stock/minimums")
        .token(admin_token())
        .json(json!({ "items": [{ "warehouseId": warehouse_id, "minimumStock": 1 }] }))
        .await
        .assert_bad_request();
}
