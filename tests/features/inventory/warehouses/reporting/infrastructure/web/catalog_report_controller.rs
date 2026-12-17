use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_token;
use crate::support::fixtures::{create_category, unique_name};
use crate::warehouses::{create_product_fixture, create_warehouse_fixture};

#[laravel::test]
async fn catalog_report_endpoints_require_authentication(app: Application) {
    app.get("/api/reports/inventory/catalog").await.assert_unauthorized();
    app.get("/api/reports/inventory/catalog/pdf")
        .await
        .assert_unauthorized();
    app.get("/api/reports/inventory/catalog/excel")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn catalog_report_returns_paginated_json(app: Application) {
    let category_id = create_category(&app, &unique_name("CatalogRepCat")).await;
    let warehouse_id = create_warehouse_fixture(
        &app,
        &unique_name("CatalogRepWH").replace(' ', "-"),
        &unique_name("Catalog Report Warehouse"),
    )
    .await;
    let code = unique_name("CATREP").replace(' ', "-").to_uppercase();
    let name = unique_name("Catalog Report Product");
    let product_id = create_product_fixture(&app, category_id, &code, &name).await;
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "quantity": 4 }] }))
        .await
        .assert_created();

    let response = app
        .get(&format!(
            "/api/reports/inventory/catalog?warehouseId={warehouse_id}&categoryId={category_id}&withStock=true"
        ))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.productId", product_id.to_string())
        .assert_json_path("content.0.sku", code)
        .assert_json_path("content.0.productName", name)
        .assert_json_path("content.0.warehouseId", warehouse_id.to_string())
        .assert_json_path("content.0.quantity", 4.0)
        .assert_json_path("content.0.baseUnit", "UNIT");
}

#[laravel::test]
async fn catalog_report_rejects_invalid_parameters(app: Application) {
    app.get("/api/reports/inventory/catalog?categoryId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/reports/inventory/catalog?warehouseId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/reports/inventory/catalog?page=-1")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/reports/inventory/catalog?size=0")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/reports/inventory/catalog/pdf?categoryId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/reports/inventory/catalog/excel?warehouseId=not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/reports/inventory/catalog/pdf?groupBy=unknown")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn catalog_report_downloads_pdf_and_excel(app: Application) {
    let category_id = create_category(&app, &unique_name("CatalogFileCat")).await;
    let product_id = create_product_fixture(
        &app,
        category_id,
        &unique_name("CFS").replace(' ', "-"),
        &unique_name("Catalog File Product"),
    )
    .await;
    let _ = product_id;

    let pdf = app
        .get(&format!("/api/reports/inventory/catalog/pdf?categoryId={category_id}"))
        .token(admin_token())
        .await;
    pdf.assert_ok()
        .assert_header_contains("content-type", "application/pdf")
        .assert_download("reporte-productos.pdf");
    assert!(pdf.text().as_bytes().starts_with(b"%PDF-"));

    let excel = app
        .get(&format!(
            "/api/reports/inventory/catalog/excel?categoryId={category_id}"
        ))
        .token(admin_token())
        .await;
    excel
        .assert_ok()
        .assert_header_contains(
            "content-type",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        )
        .assert_download("reporte-productos.xlsx");
    assert!(excel.text().as_bytes().starts_with(b"PK\x03\x04"));
    let _ = Uuid::new_v4();
}

#[laravel::test]
async fn filters_with_multi_value_query_params_and_includes_no_stock_products(app: Application) {
    let category_id = create_category(&app, &unique_name("CatalogMultiCat")).await;
    let warehouse_id = create_warehouse_fixture(
        &app,
        &unique_name("CMWH").replace(' ', "-"),
        &unique_name("Catalog Multi Warehouse"),
    )
    .await;
    let no_stock_code = unique_name("CNOSTK").replace(' ', "-").to_uppercase();
    let no_stock_name = unique_name("Catalog No Stock");
    let no_stock_id = create_product_fixture(&app, category_id, &no_stock_code, &no_stock_name).await;
    let stocked_code = unique_name("CSTK").replace(' ', "-").to_uppercase();
    let stocked_name = unique_name("Catalog Stocked");
    let stocked_id = create_product_fixture(&app, category_id, &stocked_code, &stocked_name).await;
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": stocked_id.to_string(), "quantity": 3 }] }))
        .await
        .assert_created();

    let response = app
        .get(&format!(
            "/api/reports/inventory/catalog?categoryIds[]={category_id}&warehouseIds[]={warehouse_id}&withStock=false"
        ))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.productId", no_stock_id.to_string())
        .assert_json_path("content.0.quantity", 0.0);
    let _ = no_stock_name;
}
