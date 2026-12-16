use laravel::testing::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::auth::admin_token;
use crate::support::fixtures::{create_category, unique_name};

fn unique_rif() -> String {
    let digits = (Uuid::new_v4().as_u128() % 100_000_000) as u32;
    format!("J-{digits:08}-0")
}

fn unique_code(prefix: &str) -> String {
    format!("{prefix}{}", &Uuid::new_v4().simple().to_string()[..10])
}

fn parse_id(raw: &Value) -> Uuid {
    Uuid::parse_str(raw.as_str().expect("uuid")).expect("uuid")
}

async fn setup_purchase(app: &Application) -> Value {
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
    let supplier = app
        .post("/api/suppliers")
        .token(admin_token())
        .json(json!({
            "legalName": unique_name("Supplier"),
            "type": "JURIDICO",
            "rif": unique_rif(),
            "alias": "Supplier",
            "creditDays": 30,
            "creditLimit": 100000,
            "emails": [],
            "phones": [],
            "addresses": [{ "address": "Main", "billing": true, "active": true }]
        }))
        .await;
    supplier.assert_created();
    let supplier_id = supplier.json()["id"].as_str().expect("id").to_owned();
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
    let purchase = app
        .post("/api/purchases")
        .token(admin_token())
        .json(json!({
            "supplierId": supplier_id,
            "paymentType": "CASH",
            "issueDate": "2026-12-01",
            "notes": "Report purchase",
            "lines": [{
                "productId": product_id,
                "quantity": 2,
                "unitCost": 10.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "quantity": 2 }]
            }]
        }))
        .await;
    purchase.assert_created();
    purchase.json()
}

#[laravel::test]
async fn purchase_report_endpoints_require_authentication(app: Application) {
    let id = Uuid::new_v4();
    app.get(&format!("/api/reports/purchases/{id}/pdf"))
        .await
        .assert_unauthorized();
    app.get("/api/reports/purchases/pdf").await.assert_unauthorized();
}

#[laravel::test]
async fn generates_purchase_pdf_document(app: Application) {
    let purchase = setup_purchase(&app).await;
    let id = purchase["id"].as_str().expect("id");

    let response = app
        .get(&format!("/api/reports/purchases/{id}/pdf"))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_download(&format!("compra-{id}.pdf"))
        .assert_header_contains("content-type", "application/pdf");
    assert!(response.text().starts_with("%PDF-"));

    app.get(&format!("/api/reports/purchases/{}/pdf", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get("/api/reports/purchases/not-a-uuid/pdf")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn generates_purchases_report_pdf_simple_and_detailed(app: Application) {
    let _ = setup_purchase(&app).await;
    for mode in ["SIMPLE", "DETAILED"] {
        let response = app
            .get(&format!("/api/reports/purchases/pdf?mode={mode}"))
            .token(admin_token())
            .await;
        response
            .assert_ok()
            .assert_header_contains("content-type", "application/pdf");
        assert!(response.text().starts_with("%PDF-"));
    }
}

#[laravel::test]
async fn purchase_report_filters_can_be_empty(app: Application) {
    let _ = setup_purchase(&app).await;
    let purchase_id = parse_id(&json!(Uuid::new_v4().to_string()));
    let response = app
        .get(&format!(
            "/api/reports/purchases/pdf?supplierId={purchase_id}&status=DRAFT&mode=simple"
        ))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_header_contains("content-type", "application/pdf");
}
