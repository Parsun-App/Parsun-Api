use laravel::testing::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::support::auth::admin_token;
use crate::support::fixtures::{create_category, unique_name};

fn unique_code(prefix: &str) -> String {
    format!("{prefix}{}", &Uuid::new_v4().simple().to_string()[..10])
}

#[laravel::test]
async fn inventory_report_endpoints_require_authentication(app: Application) {
    app.get("/api/reports/purchases/inventory/pdf")
        .await
        .assert_unauthorized();
    app.get("/api/reports/purchases/inventory/excel")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn generates_purchase_inventory_report_pdf_and_excel(app: Application) {
    let warehouse = app
        .post("/api/warehouses")
        .token(admin_token())
        .json(json!({
            "code": unique_code("W"),
            "name": unique_name("Warehouse"),
            "address": "Report address"
        }))
        .await;
    warehouse.assert_created();
    let warehouse_id = warehouse.json()["id"].as_str().expect("id").to_owned();
    let category_id = create_category(&app, &unique_name("InventoryReportCategory")).await;
    app.post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": unique_code("P"),
            "name": unique_name("InventoryReportProduct"),
            "categoryId": category_id
        }))
        .await
        .assert_created();

    let pdf = app
        .get(&format!(
            "/api/reports/purchases/inventory/pdf?warehouseId={warehouse_id}"
        ))
        .token(admin_token())
        .await;
    pdf.assert_ok()
        .assert_header_contains("content-type", "application/pdf");
    assert!(pdf.text().starts_with("%PDF-"));

    let excel = app
        .get(&format!(
            "/api/reports/purchases/inventory/excel?warehouseId={warehouse_id}"
        ))
        .token(admin_token())
        .await;
    excel.assert_ok().assert_header_contains(
        "content-type",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    );
    assert!(excel.text().starts_with("PK"));

    let filtered = app
        .get(&format!(
            "/api/reports/purchases/inventory/pdf?warehouseId={warehouse_id}&categoryId={category_id}&search=InventoryReport&groupBy=product"
        ))
        .token(admin_token())
        .await;
    filtered
        .assert_ok()
        .assert_header_contains("content-type", "application/pdf");
    assert!(filtered.text().starts_with("%PDF-"));
}

#[laravel::test]
async fn inventory_report_rejects_invalid_uuid_filters(app: Application) {
    app.get("/api/reports/purchases/inventory/pdf?warehouseId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/reports/purchases/inventory/excel?categoryId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/reports/purchases/inventory/pdf?groupBy=unknown")
        .token(admin_token())
        .await
        .assert_bad_request();

    let valid = Uuid::new_v4();
    app.get(&format!(
        "/api/reports/purchases/inventory/pdf?warehouseId={valid},{valid}"
    ))
    .token(admin_token())
    .await
    .assert_ok();
}
