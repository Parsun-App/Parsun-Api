// @custom-mod
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_token;
use crate::support::fixtures::unique_name;

pub mod payables_controller;
pub mod payables_reports_controller;
pub mod payment_controller;
pub mod payment_method_controller;
pub mod payment_reports_controller;
pub mod receivables_controller;
pub mod receivables_reports_controller;
pub mod supplier_balance_controller;
pub mod supplier_payment_controller;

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
        .json(json!({ "name": name, "description": "Test method" }))
        .await;
    response.assert_created();
    parse_uuid(&response.json(), "id")
}

pub async fn create_warehouse(app: &Application, label: &str) -> Uuid {
    let code = format!("WH{}", &Uuid::new_v4().simple().to_string()[..8]).to_uppercase();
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
    let category_id = crate::support::fixtures::create_category(app, &unique_name("FinanceCat")).await;
    let code = format!("P{}", &Uuid::new_v4().simple().to_string()[..10]).to_uppercase();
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

pub async fn create_customer(
    app: &Application,
    label: &str,
    portal_access: bool,
    warehouse_id: Uuid,
) -> (Uuid, String) {
    let rif = unique_rif();
    let response = app
        .post("/api/customers")
        .token(admin_token())
        .json(json!({
            "legalName": unique_name(label),
            "type": "BUSINESS",
            "rif": rif,
            "alias": unique_name("Alias"),
            "creditDays": 30,
            "creditLimit": 1000.0,
            "active": true,
            "portalAccess": portal_access,
            "emails": [{ "email": format!("{}@test.local", Uuid::new_v4().simple()) }],
            "phones": [{ "phone": "+58-212-5550000" }],
            "addresses": [{ "address": "Av. Test 123", "billing": true, "active": true }],
            "warehouseIds": [warehouse_id],
            "notes": "Finance fixture"
        }))
        .await;
    response.assert_created();
    let id = parse_uuid(&response.json(), "id");
    (id, rif)
}

pub async fn create_supplier(app: &Application, label: &str) -> Uuid {
    let rif = unique_rif();
    let response = app
        .post("/api/suppliers")
        .token(admin_token())
        .json(json!({
            "legalName": unique_name(label),
            "type": "JURIDICO",
            "rif": rif,
            "alias": unique_name("SupplierAlias"),
            "creditDays": 30,
            "creditLimit": 500.0,
            "emails": [{ "email": format!("{}@supplier.local", Uuid::new_v4().simple()) }],
            "phones": [{ "phone": "+58-212-5551111" }],
            "addresses": [{ "address": "Supplier St 1", "billing": true, "active": true }]
        }))
        .await;
    response.assert_created();
    parse_uuid(&response.json(), "id")
}

pub async fn add_stock(app: &Application, warehouse_id: Uuid, product_id: Uuid, quantity: f64) {
    let response = app
        .post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({
            "items": [{ "productId": product_id.to_string(), "quantity": quantity, "notes": "Fixture" }]
        }))
        .await;
    response.assert_created();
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
            "notes": "Finance invoice fixture",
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
    let confirm = app
        .put(&format!("/api/invoices/{invoice_id}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await;
    confirm.assert_ok();
    invoice_id
}

pub async fn create_payment(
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
            "referenceNumber": format!("REF-{}", Uuid::new_v4().simple()),
            "paymentDate": "2026-12-16",
            "notes": "Fixture payment",
            "targetInvoiceId": invoice_id
        }))
        .await;
    response.assert_created();
    response.json()
}

pub async fn create_purchase(
    app: &Application,
    supplier_id: Uuid,
    product_id: Uuid,
    warehouse_id: Uuid,
    quantity: f64,
    unit_cost: f64,
) -> Uuid {
    let response = app
        .post("/api/purchases")
        .token(admin_token())
        .json(json!({
            "supplierId": supplier_id,
            "paymentType": "CREDIT",
            "issueDate": "2026-12-16",
            "dueDate": "2026-12-31",
            "notes": "Finance purchase fixture",
            "lines": [{
                "productId": product_id,
                "quantity": quantity,
                "unitCost": unit_cost,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "quantity": quantity }]
            }]
        }))
        .await;
    response.assert_created();
    parse_uuid(&response.json(), "id")
}
