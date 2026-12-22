pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod reporting;

use laravel::testing::prelude::*;
use serde_json::Value;
use uuid::Uuid;

use crate::support::auth::{admin_id, admin_token};
use crate::support::fixtures::{create_category, seed_stock_for_all_warehouses, unique_name};

pub(crate) fn admin_jwt() -> app::shared::infrastructure::security::JwtUser {
    app::shared::infrastructure::security::JwtUser {
        id: admin_id(),
        email: "gabriel@gmail.com".into(),
        role: "SUPER_ADMIN".into(),
    }
}

pub(crate) async fn download_bytes(download: laravel::http::Download) -> Vec<u8> {
    use laravel::http::IntoResponse;
    let response = download.into_response().into_http();
    laravel::axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body")
        .to_vec()
}

pub(crate) struct SalesFixture {
    pub customer_id: Uuid,
    pub customer_name: String,
    pub customer_rif: String,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub warehouse_id: Uuid,
    pub category_id: Uuid,
}

pub(crate) fn short_id() -> String {
    Uuid::new_v4().simple().to_string()[..8].to_owned()
}

pub(crate) async fn create_warehouse(app: &Application) -> Uuid {
    let code = format!("WH{}", short_id().to_uppercase());
    let response = app
        .post("/api/warehouses")
        .token(admin_token())
        .json(json!({
            "code": code,
            "name": unique_name("Warehouse"),
            "address": "Calle Almacen 1",
            "postalCode": "1060"
        }))
        .await;
    response.assert_created();
    parse_uuid(&response.json()["id"], "warehouse id")
}

pub(crate) async fn create_customer(app: &Application, warehouse_id: Uuid) -> (Uuid, String, String) {
    let name = unique_name("Customer");
    let alias = format!("Alias {}", short_id());
    let suffix = Uuid::new_v4().as_u128() % 100_000_000;
    let rif = format!("J-{suffix:08}-9");
    let response = app
        .post("/api/customers")
        .token(admin_token())
        .json(json!({
            "legalName": name,
            "type": "BUSINESS",
            "rif": rif,
            "alias": alias,
            "creditDays": 30,
            "creditLimit": 100000,
            "active": true,
            "notes": "Test customer",
            "addresses": [{ "address": "Calle Principal 1", "billing": true, "active": true }],
            "warehouseIds": [warehouse_id],
            "notes": "Fixture customer"
        }))
        .await;
    response.assert_created();
    let id = parse_uuid(&response.json()["id"], "customer id");
    (id, name, rif)
}

pub(crate) async fn create_product(app: &Application, category_id: Uuid) -> (Uuid, String, String) {
    let name = unique_name("Product");
    let code = format!("P{}", short_id().to_uppercase());
    let response = app
        .post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": code,
            "name": name,
            "categoryId": category_id,
            "baseUnit": "UNIT"
        }))
        .await;
    response.assert_created();
    let body = response.json();
    (
        parse_uuid(&body["id"], "product id"),
        name,
        body["code"].as_str().unwrap_or(&code).to_owned(),
    )
}

pub(crate) async fn create_sales_fixture(app: &Application) -> SalesFixture {
    let category_id = create_category(app, &unique_name("Invoice Category")).await;
    let warehouse_id = create_warehouse(app).await;
    let (customer_id, customer_name, customer_rif) = create_customer(app, warehouse_id).await;
    let (product_id, product_name, product_code) = create_product(app, category_id).await;
    seed_stock_for_all_warehouses(product_id, 1000.0).await;
    SalesFixture {
        customer_id,
        customer_name,
        customer_rif,
        product_id,
        product_code,
        product_name,
        warehouse_id,
        category_id,
    }
}

pub(crate) async fn create_draft_invoice(app: &Application, fixture: &SalesFixture, payment_type: &str) -> Value {
    let response = app
        .post("/api/invoices")
        .token(admin_token())
        .json(create_invoice_payload(fixture, payment_type, 2.0, 10.0))
        .await;
    response.assert_created();
    response.json()
}

pub(crate) fn create_invoice_payload(
    fixture: &SalesFixture,
    payment_type: &str,
    quantity: f64,
    unit_price: f64,
) -> Value {
    json!({
        "customerId": fixture.customer_id,
        "paymentType": payment_type,
        "notes": "Fixture invoice",
        "lines": [{
            "productId": fixture.product_id,
            "quantity": quantity,
            "unitPrice": unit_price,
            "warehouseAllocations": [{
                "warehouseId": fixture.warehouse_id,
                "allocated": quantity
            }]
        }]
    })
}

pub(crate) async fn create_confirmed_credit_invoice(app: &Application, fixture: &SalesFixture) -> Value {
    let invoice = create_draft_invoice(app, fixture, "CREDIT").await;
    let id = invoice["id"].as_str().expect("invoice id").to_owned();
    app.put(&format!("/api/invoices/{id}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_ok();
    app.get(&format!("/api/invoices/{id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .json()
}

pub(crate) async fn create_order(app: &Application, fixture: &SalesFixture, confirm: bool) -> Value {
    let response = app
        .post("/api/orders")
        .token(admin_token())
        .json(json!({
            "customerId": fixture.customer_id,
            "notes": "Fixture order",
            "lines": [{
                "productId": fixture.product_id,
                "quantity": 3.0,
                "unitPrice": 12.0,
                "warehouseAllocations": [{
                    "warehouseId": fixture.warehouse_id,
                    "allocated": 3.0
                }]
            }]
        }))
        .await;
    response.assert_created();
    let order = response.json();
    if confirm {
        let id = order["id"].as_str().expect("order id").to_owned();
        app.put(&format!("/api/orders/{id}/confirm"))
            .token(admin_token())
            .await
            .assert_ok();
        return app.get(&format!("/api/orders/{id}")).token(admin_token()).await.json();
    }
    order
}

pub(crate) async fn create_quote(app: &Application, fixture: &SalesFixture) -> Value {
    let response = app
        .post("/api/quotes")
        .token(admin_token())
        .json(json!({
            "customerId": fixture.customer_id,
            "expiryDate": "2099-12-31",
            "notes": "Fixture quote",
            "lines": [{
                "productId": fixture.product_id,
                "quantity": 2.0,
                "unitPrice": 15.0,
                "warehouseAllocations": [{
                    "warehouseId": fixture.warehouse_id,
                    "allocatedQuantity": 2.0
                }]
            }]
        }))
        .await;
    response.assert_created();
    response.json()
}

pub(crate) fn parse_uuid(value: &Value, label: &str) -> Uuid {
    value
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("expected valid uuid for {label}: {value}"))
}
