// @custom-mod
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_token;
use crate::support::fixtures::unique_name;

pub mod portal_auth_controller;
pub mod portal_dashboard_controller;
pub mod portal_invoice_controller;
pub mod portal_notification_controller;
pub mod portal_order_controller;
pub mod portal_payment_controller;
pub mod portal_product_controller;
pub mod portal_profile_controller;
pub mod portal_quote_controller;

pub fn unique_rif() -> String {
    let n = Uuid::new_v4().as_u128() % 100_000_000;
    format!("J-{n:08}-{}", n % 10)
}

fn parse_uuid(value: &serde_json::Value, field: &str) -> Uuid {
    value[field]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("missing uuid field {field} in {value}"))
}

pub async fn ensure_payment_method_base() {
    let connection = laravel::db::default_connection().expect("db connection");
    connection
        .query(laravel::db::AssertSqlSafe(
            "INSERT INTO payment_methods (id, code, name, description, is_active, created_at, updated_at)
             VALUES ('00000000-0000-0000-0000-000000000001', 'PM-0000', 'Seed Method', 'Seed', true, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
             ON CONFLICT (code) DO NOTHING".to_string(),
        ))
        .insert()
        .await
        .expect("seed payment method");
}

pub async fn create_payment_method(app: &Application, name: &str) -> Uuid {
    ensure_payment_method_base().await;
    let response = app
        .post("/api/payment-methods")
        .token(admin_token())
        .json(json!({ "name": name, "description": "Portal test method" }))
        .await;
    response.assert_created();
    parse_uuid(&response.json(), "id")
}

pub async fn create_warehouse(app: &Application, label: &str) -> Uuid {
    let code = format!("PWH{}", &Uuid::new_v4().simple().to_string()[..8]).to_uppercase();
    let response = app
        .post("/api/warehouses")
        .token(admin_token())
        .json(json!({
            "code": code,
            "name": unique_name(label),
            "address": "Warehouse address 1",
            "state": "Distrito Capital",
            "municipality": "Caracas",
            "postalCode": "1010"
        }))
        .await;
    response.assert_created();
    parse_uuid(&response.json(), "id")
}

pub async fn create_product(app: &Application, label: &str) -> Uuid {
    let category_id = crate::support::fixtures::create_category(app, &unique_name("PortalCat")).await;
    let code = format!("PP{}", &Uuid::new_v4().simple().to_string()[..10]).to_uppercase();
    let response = app
        .post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": code,
            "name": unique_name(label),
            "categoryId": category_id,
            "purchasePrice": 10.0,
            "baseUnit": "UNIT"
        }))
        .await;
    response.assert_created();
    Uuid::parse_str(response.json()["id"].as_str().expect("product id")).expect("uuid")
}

pub async fn add_stock(app: &Application, warehouse_id: Uuid, product_id: Uuid, quantity: f64) {
    let response = app
        .post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({
            "items": [{ "productId": product_id.to_string(), "quantity": quantity, "notes": "Portal fixture" }]
        }))
        .await;
    response.assert_created();
}

pub async fn create_customer(
    app: &Application,
    label: &str,
    portal_access: bool,
    warehouse_ids: &[Uuid],
) -> (Uuid, String) {
    let rif = unique_rif();
    let response = app
        .post("/api/customers")
        .token(admin_token())
        .json(json!({
            "legalName": unique_name(label),
            "type": "BUSINESS",
            "rif": rif,
            "alias": unique_name("PortalAlias"),
            "creditDays": 30,
            "creditLimit": 1000.0,
            "active": true,
            "portalAccess": portal_access,
            "emails": [{ "email": format!("{}@portal.local", Uuid::new_v4().simple()) }],
            "phones": [{ "phone": "+58-212-5550000" }],
            "addresses": [{ "address": "Av. Portal 123", "billing": true, "active": true }],
            "warehouseIds": warehouse_ids,
            "notes": "Portal fixture"
        }))
        .await;
    response.assert_created();
    let id = parse_uuid(&response.json(), "id");
    (id, rif)
}

pub async fn login_customer(app: &Application, rif: &str) -> serde_json::Value {
    let response = app
        .post("/api/portal/auth/login")
        .json(json!({ "rif": rif, "password": rif }))
        .await;
    response.assert_ok();
    response.json()
}

pub async fn login_customer_with_password(app: &Application, rif: &str, password: &str) -> serde_json::Value {
    let response = app
        .post("/api/portal/auth/login")
        .json(json!({ "rif": rif, "password": password }))
        .await;
    response.assert_ok();
    response.json()
}

pub async fn create_invoice(
    app: &Application,
    customer_id: Uuid,
    product_id: Uuid,
    warehouse_id: Uuid,
    quantity: f64,
    unit_price: f64,
) -> Uuid {
    let response = app
        .post("/api/invoices")
        .token(admin_token())
        .json(json!({
            "customerId": customer_id,
            "paymentType": "CREDIT",
            "notes": "Portal invoice fixture",
            "lines": [{
                "productId": product_id,
                "quantity": quantity,
                "unitPrice": unit_price,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "allocated": quantity }]
            }]
        }))
        .await;
    response.assert_created();
    let invoice_id = parse_uuid(&response.json(), "id");
    app.put(&format!("/api/invoices/{invoice_id}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_ok();
    invoice_id
}

pub async fn create_finance_payment(
    app: &Application,
    customer_id: Uuid,
    invoice_id: Uuid,
    payment_method_id: Option<Uuid>,
    amount: f64,
    status: &str,
) -> serde_json::Value {
    let response = app
        .post("/api/payments")
        .token(admin_token())
        .json(json!({
            "customerId": customer_id,
            "status": status,
            "amount": amount,
            "paymentMethodId": payment_method_id,
            "referenceNumber": format!("PREF-{}", Uuid::new_v4().simple()),
            "paymentDate": "2026-12-16",
            "notes": "Portal finance payment fixture",
            "targetInvoiceId": invoice_id
        }))
        .await;
    response.assert_created();
    response.json()
}

pub struct PortalFixture {
    pub warehouse: Uuid,
    pub product: Uuid,
    pub customer: Uuid,
    pub rif: String,
    pub token: String,
    pub refresh_token: String,
    pub invoice: Uuid,
    pub payment_method: Uuid,
}

pub async fn portal_fixture(app: &Application, label: &str) -> PortalFixture {
    let warehouse = create_warehouse(app, &format!("{label}WH")).await;
    let product = create_product(app, &format!("{label}Product")).await;
    add_stock(app, warehouse, product, 20.0).await;
    let (customer, rif) = create_customer(app, &format!("{label}Customer"), true, &[warehouse]).await;
    let session = login_customer(app, &rif).await;
    let token = session["accessToken"].as_str().expect("token").to_owned();
    let refresh_token = session["refreshToken"].as_str().expect("refresh token").to_owned();
    let invoice = create_invoice(app, customer, product, warehouse, 1.0, 100.0).await;
    let payment_method = create_payment_method(app, &unique_name(&format!("{label}PM"))).await;
    PortalFixture {
        warehouse,
        product,
        customer,
        rif,
        token,
        refresh_token,
        invoice,
        payment_method,
    }
}
