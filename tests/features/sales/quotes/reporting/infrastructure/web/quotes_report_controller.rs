use laravel::testing::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::auth::admin_token;
use crate::support::fixtures::{create_category, seed_stock_for_all_warehouses, unique_name};

fn unique_rif() -> String {
    let digits = (Uuid::new_v4().as_u128() % 100_000_000) as u32;
    format!("J-{digits:08}-0")
}

fn unique_code(prefix: &str) -> String {
    let raw = Uuid::new_v4().simple().to_string();
    format!("{prefix}{}", &raw[..10])
}

async fn setup_quote(app: &Application) -> Value {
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
    let customer = app
        .post("/api/customers")
        .token(admin_token())
        .json(json!({
            "legalName": unique_name("ReportCustomer"),
            "type": "BUSINESS",
            "rif": unique_rif(),
            "alias": "Customer",
            "creditDays": 30,
            "creditLimit": 1000,
            "active": true,
            "notes": "Test customer",
            "addresses": [{ "address": "Main", "billing": true, "active": true }],
            "warehouseIds": [warehouse_id]
        }))
        .await;
    customer.assert_created();
    let customer_id = customer.json()["id"].as_str().expect("id").to_owned();
    let category_id = create_category(app, &unique_name("ReportCategory")).await;
    let product = app
        .post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": unique_code("P"),
            "name": unique_name("ReportProduct"),
            "categoryId": category_id
        }))
        .await;
    product.assert_created();
    let product_id = product.json()["id"].as_str().expect("id").to_owned();
    let product_uuid = Uuid::parse_str(&product_id).expect("product uuid");
    seed_stock_for_all_warehouses(product_uuid, 1000.0).await;
    let quote = app
        .post("/api/quotes")
        .token(admin_token())
        .json(json!({
            "customerId": customer_id,
            "notes": "Report notes",
            "lines": [{
                "productId": product_id,
                "quantity": 2,
                "unitPrice": 15.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "allocatedQuantity": 2 }]
            }]
        }))
        .await;
    quote.assert_created();
    quote.json()
}

#[laravel::test]
async fn quote_report_endpoints_require_authentication(app: Application) {
    let id = Uuid::new_v4();
    app.get(&format!("/api/reports/quotes/{id}/pdf"))
        .await
        .assert_unauthorized();
    app.get("/api/reports/quotes/pdf").await.assert_unauthorized();
}

#[laravel::test]
async fn generates_quote_pdf_document(app: Application) {
    let quote = setup_quote(&app).await;
    let id = quote["id"].as_str().expect("id");

    let response = app
        .get(&format!("/api/reports/quotes/{id}/pdf"))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_download(&format!("presupuesto-{id}.pdf"))
        .assert_header_contains("content-type", "application/pdf");
    assert!(response.text().starts_with("%PDF-"));

    app.get(&format!("/api/reports/quotes/{}/pdf", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get("/api/reports/quotes/not-a-uuid/pdf")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn generates_quotes_report_pdf(app: Application) {
    let _ = setup_quote(&app).await;
    let response = app.get("/api/reports/quotes/pdf").token(admin_token()).await;
    response
        .assert_ok()
        .assert_header_contains("content-type", "application/pdf");
    assert!(response.text().starts_with("%PDF-"));
}
