use laravel::testing::prelude::*;

use crate::support::auth::admin_token;
use crate::support::fixtures::{create_category, unique_name};
use crate::warehouses::{create_product_fixture, create_warehouse_fixture};

#[laravel::test]
async fn stock_overview_requires_authentication(app: Application) {
    app.get("/api/warehouses/stock").await.assert_unauthorized();
}

#[laravel::test]
async fn returns_stock_overview_with_summary_options_and_filters(app: Application) {
    let category_id = create_category(&app, &unique_name("Overview Cat")).await;
    let warehouse_id = create_warehouse_fixture(
        &app,
        &unique_name("OverviewWH").replace(' ', "-"),
        &unique_name("Overview Warehouse"),
    )
    .await;
    let code = unique_name("OVW").replace(' ', "-").to_uppercase();
    let name = unique_name("Overview Product");
    let product_id = create_product_fixture(&app, category_id, &code, &name).await;
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "quantity": 5 }] }))
        .await
        .assert_created();

    let response = app
        .get("/api/warehouses/stock?page=0&size=10")
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_json_path("groupBy", "NONE")
        .assert_json_path("summary.productCount", 1)
        .assert_json_path("summary.warehouseCount", 1)
        .assert_json_path("summary.totalQuantity", 5.0)
        .assert_json_path("summary.reservedQuantity", 0.0)
        .assert_json_path("summary.availableQuantity", 5.0)
        .assert_json_path("stock.totalElements", 1)
        .assert_json_path("stock.content.0.productId", product_id.to_string())
        .assert_json_path("stock.content.0.productCode", code.clone())
        .assert_json_path("stock.content.0.productName", name.clone())
        .assert_json_path("stock.content.0.warehouseId", warehouse_id.to_string())
        .assert_json_path("stock.content.0.quantity", 5.0)
        .assert_json_path("groups", json!(null));

    let filtered = app
        .get(&format!(
            "/api/warehouses/stock?warehouseId={warehouse_id}&categoryId={category_id}&search={code}"
        ))
        .token(admin_token())
        .await;
    filtered
        .assert_ok()
        .assert_json_path("stock.totalElements", 1)
        .assert_json_count_at("stock.content", 1);

    let no_match = app
        .get("/api/warehouses/stock?search=NoMatchNoSuchProduct")
        .token(admin_token())
        .await;
    no_match
        .assert_ok()
        .assert_json_path("stock.totalElements", 0)
        .assert_json_path("summary.productCount", 0);

    let grouped = app
        .get("/api/warehouses/stock?groupBy=PRODUCT")
        .token(admin_token())
        .await;
    grouped
        .assert_ok()
        .assert_json_path("groupBy", "PRODUCT")
        .assert_json_path("stock", json!(null))
        .assert_json_path("groups.totalElements", 1)
        .assert_json_count_at("groups.content", 1)
        .assert_json_path("groups.content.0.name", name)
        .assert_json_path("groups.content.0.quantity", 5.0)
        .assert_json_path("groups.content.0.items.0.productId", product_id.to_string());

    let grouped = app
        .get("/api/warehouses/stock?groupBy=WAREHOUSE")
        .token(admin_token())
        .await;
    grouped
        .assert_ok()
        .assert_json_path("groupBy", "WAREHOUSE")
        .assert_json_path("stock", json!(null))
        .assert_json_path("groups.totalElements", 1)
        .assert_json_path("groups.content.0.id", warehouse_id.to_string());
}

#[laravel::test]
async fn rejects_invalid_stock_overview_parameters(app: Application) {
    app.get("/api/warehouses/stock?groupBy=INVALID")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/warehouses/stock?warehouseId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/warehouses/stock?categoryId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/warehouses/stock?page=-1")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/warehouses/stock?size=0")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/warehouses/stock?size=101")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get(&format!("/api/warehouses/stock?search={}", "x".repeat(201)))
        .token(admin_token())
        .await
        .assert_bad_request();
}
