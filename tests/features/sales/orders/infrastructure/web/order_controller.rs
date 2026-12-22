use laravel::testing::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::auth::{admin_token, operator_token};
use crate::support::fixtures::{create_category, seed_stock_for_all_warehouses, unique_name};

fn unique_rif() -> String {
    let digits = (Uuid::new_v4().as_u128() % 100_000_000) as u32;
    format!("J-{digits:08}-0")
}

fn unique_code(prefix: &str) -> String {
    let raw = Uuid::new_v4().simple().to_string();
    format!("{prefix}{}", &raw[..10])
}

fn parse_id(raw: &Value) -> Uuid {
    Uuid::parse_str(raw.as_str().expect("uuid string")).expect("valid uuid")
}

async fn create_warehouse(app: &Application) -> Uuid {
    let response = app
        .post("/api/warehouses")
        .token(admin_token())
        .json(json!({
            "code": unique_code("W"),
            "name": unique_name("Warehouse"),
            "address": "Test address"
        }))
        .await;
    response.assert_created();
    parse_id(&response.json()["id"])
}

async fn create_customer(app: &Application, warehouse_id: Uuid) -> Uuid {
    let response = app
        .post("/api/customers")
        .token(admin_token())
        .json(json!({
            "legalName": unique_name("Customer"),
            "type": "BUSINESS",
            "rif": unique_rif(),
            "alias": "Customer",
            "creditDays": 30,
            "creditLimit": 1000,
            "active": true,
            "portalAccess": false,
            "emails": [],
            "phones": [],
            "notes": "Test customer",
            "addresses": [{ "address": "Main street", "billing": true, "active": true }],
            "warehouseIds": [warehouse_id]
        }))
        .await;
    response.assert_created();
    parse_id(&response.json()["id"])
}

async fn create_product(app: &Application) -> (Uuid, String) {
    let category_id = create_category(app, &unique_name("OrderCategory")).await;
    let name = unique_name("OrderProduct");
    let response = app
        .post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": unique_code("P"),
            "name": name,
            "categoryId": category_id,
            "baseUnit": "UNIT",
            "purchasePrice": 8.5
        }))
        .await;
    response.assert_created();
    let id = parse_id(&response.json()["id"]);
    seed_stock_for_all_warehouses(id, 1000.0).await;
    (id, name)
}

async fn create_order(app: &Application, customer_id: Uuid, product_id: Uuid, warehouse_id: Uuid) -> Value {
    let response = app
        .post("/api/orders")
        .token(admin_token())
        .json(json!({
            "customerId": customer_id,
            "notes": "Test order",
            "lines": [{
                "productId": product_id,
                "quantity": 2,
                "unitPrice": 25.5,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "allocated": 2 }]
            }]
        }))
        .await;
    response.assert_created();
    response.json()
}

#[laravel::test]
async fn requires_authentication_for_order_endpoints(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/orders").await.assert_unauthorized();
    app.post("/api/orders").json(json!({})).await.assert_unauthorized();
    app.get(&format!("/api/orders/{id}")).await.assert_unauthorized();
    app.put(&format!("/api/orders/{id}"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/orders/{id}/confirm"))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/orders/{id}/cancel"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/orders/{id}/convert-to-invoice"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.delete(&format!("/api/orders/{id}")).await.assert_unauthorized();
}

#[laravel::test]
async fn creates_order_and_persists_lines_and_allocations(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, product_name) = create_product(&app).await;

    let response = app
        .post("/api/orders")
        .token(admin_token())
        .json(json!({
            "customerId": customer_id,
            "notes": "Test order",
            "lines": [{
                "productId": product_id,
                "quantity": 2,
                "unitPrice": 25.5,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "allocated": 2 }]
            }]
        }))
        .await;
    response
        .assert_created()
        .assert_json_path("status", "DRAFT")
        .assert_json_path("subtotal", 51.0)
        .assert_json_path("customerId", customer_id.to_string())
        .assert_json_path("lines.0.productName", product_name)
        .assert_json_path("lines.0.warehouseAllocations.0.warehouseId", warehouse_id.to_string());
    let body = response.json();
    let id = parse_id(&body["id"]);
    assert!(body["orderNumber"].as_str().expect("number").starts_with("ORD-"));

    app.assert_database_has(
        "orders",
        json!({ "id": id.to_string(), "customer_id": customer_id.to_string(), "status": "DRAFT" }),
    )
    .await;
    app.assert_database_has(
        "order_lines",
        json!({ "order_id": id.to_string(), "product_id": product_id.to_string() }),
    )
    .await;
    app.assert_database_has(
        "order_line_allocations",
        json!({ "warehouse_id": warehouse_id.to_string(), "allocated": 2 }),
    )
    .await;
}

#[laravel::test]
async fn admin_creates_and_operator_lists_orders(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;

    app.post("/api/orders")
        .token(admin_token())
        .json(json!({
            "customerId": customer_id,
            "notes": "Operator order",
            "lines": [{
                "productId": product_id,
                "quantity": 1,
                "unitPrice": 10.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "allocated": 1 }]
            }]
        }))
        .await
        .assert_created();

    app.get(&format!("/api/orders?customerId={customer_id}&status=ALL"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1);
}

#[laravel::test]
async fn rejects_invalid_order_creation_payloads(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;

    app.post("/api/orders")
        .token(admin_token())
        .json(json!({ "notes": "missing customer" }))
        .await
        .assert_bad_request();

    app.post("/api/orders")
        .token(admin_token())
        .json(json!({
            "customerId": customer_id,
            "lines": [{
                "productId": product_id,
                "quantity": 0,
                "unitPrice": 10.0
            }]
        }))
        .await
        .assert_bad_request();

    app.post("/api/orders")
        .token(admin_token())
        .json(json!({
            "customerId": customer_id,
            "lines": [{
                "productId": Uuid::new_v4(),
                "quantity": 1,
                "unitPrice": 10.0
            }]
        }))
        .await
        .assert_bad_request();

    app.post("/api/orders")
        .token(admin_token())
        .json(json!({
            "customerId": customer_id,
            "lines": [{
                "productId": product_id,
                "quantity": 1,
                "unitPrice": -5.0
            }]
        }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn gets_order_detail_and_handles_missing_or_invalid_id(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;
    let order = create_order(&app, customer_id, product_id, warehouse_id).await;
    let id = parse_id(&order["id"]);

    app.get(&format!("/api/orders/{id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("id", id.to_string())
        .assert_json_path("lines.0.productId", product_id.to_string());

    app.get(&format!("/api/orders/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get("/api/orders/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn lists_orders_with_filters_and_actions(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;
    create_order(&app, customer_id, product_id, warehouse_id).await;

    app.get(&format!("/api/orders?customerId={customer_id}&status=DRAFT&search=ORD"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.lineCount", 1);

    app.get(&format!("/api/orders?customerId={customer_id}&action=EDIT"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1);
    app.get(&format!("/api/orders?customerId={customer_id}&action=DELETE"))
        .token(admin_token())
        .await
        .assert_ok();
    app.get("/api/orders?action=INVALID")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn updates_order_and_persists_changes(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;
    let order = create_order(&app, customer_id, product_id, warehouse_id).await;
    let id = parse_id(&order["id"]);

    app.put(&format!("/api/orders/{id}"))
        .token(admin_token())
        .json(json!({
            "notes": "Updated order",
            "lines": [{
                "productId": product_id,
                "quantity": 3,
                "unitPrice": 20.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "allocated": 3 }]
            }]
        }))
        .await
        .assert_ok()
        .assert_json_path("notes", "Updated order")
        .assert_json_path("subtotal", 60.0);

    app.assert_database_has("orders", json!({ "id": id.to_string(), "notes": "Updated order" }))
        .await;

    app.put(&format!("/api/orders/{}", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "notes": "x", "lines": [] }))
        .await
        .assert_not_found();
}

#[laravel::test]
async fn confirms_and_cancels_order_with_state_transitions(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;
    let order = create_order(&app, customer_id, product_id, warehouse_id).await;
    let id = parse_id(&order["id"]);

    app.put(&format!("/api/orders/{id}/confirm"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("status", "CONFIRMED");
    app.assert_database_has("orders", json!({ "id": id.to_string(), "status": "CONFIRMED" }))
        .await;

    app.put(&format!("/api/orders/{id}/confirm"))
        .token(admin_token())
        .await
        .assert_status(409);

    app.put(&format!("/api/orders/{id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "   " }))
        .await
        .assert_bad_request();
    app.put(&format!("/api/orders/{id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Cliente desistio" }))
        .await
        .assert_ok()
        .assert_json_path("status", "CANCELLED")
        .assert_json_path("cancelledReason", "Cliente desistio");

    app.put(&format!("/api/orders/{}/confirm", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.put(&format!("/api/orders/{}/cancel", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "reason": "x" }))
        .await
        .assert_not_found();
}

#[laravel::test]
async fn converts_confirmed_order_to_invoice(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;
    let order = create_order(&app, customer_id, product_id, warehouse_id).await;
    let id = parse_id(&order["id"]);

    app.post(&format!("/api/orders/{id}/convert-to-invoice"))
        .token(admin_token())
        .json(json!({ "paymentType": "CASH" }))
        .await
        .assert_status(409);

    app.put(&format!("/api/orders/{id}/confirm"))
        .token(admin_token())
        .await
        .assert_ok();

    app.post(&format!("/api/orders/{id}/convert-to-invoice"))
        .token(admin_token())
        .json(json!({ "paymentType": "OTHER" }))
        .await
        .assert_bad_request();

    let response = app
        .post(&format!("/api/orders/{id}/convert-to-invoice"))
        .token(admin_token())
        .json(json!({ "paymentType": "CASH", "issueDate": "2026-12-16" }))
        .await;
    response
        .assert_ok()
        .assert_json_path("orderId", id.to_string())
        .assert_json_path("orderStatus", "INVOICED");
    let invoice_id = parse_id(&response.json()["invoiceId"]);

    app.assert_database_has(
        "orders",
        json!({ "id": id.to_string(), "status": "INVOICED", "invoice_id": invoice_id.to_string() }),
    )
    .await;
    app.assert_database_has(
        "invoices",
        json!({ "id": invoice_id.to_string(), "status": "PAID", "payment_type": "CASH" }),
    )
    .await;
    app.assert_database_has(
        "invoice_order_links",
        json!({ "invoice_id": invoice_id.to_string(), "order_id": id.to_string() }),
    )
    .await;

    app.post(&format!("/api/orders/{id}/convert-to-invoice"))
        .token(admin_token())
        .json(json!({ "paymentType": "CASH" }))
        .await
        .assert_status(409);
    app.post(&format!("/api/orders/{}/convert-to-invoice", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "paymentType": "CASH" }))
        .await
        .assert_not_found();
}

#[laravel::test]
async fn deletes_draft_order_and_rejects_confirmed_deletion(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;
    let draft = create_order(&app, customer_id, product_id, warehouse_id).await;
    let draft_id = parse_id(&draft["id"]);

    app.delete(&format!("/api/orders/{draft_id}"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.get(&format!("/api/orders/{draft_id}"))
        .token(admin_token())
        .await
        .assert_not_found();
    app.assert_database_missing("orders", json!({ "id": draft_id.to_string() }))
        .await;

    let confirmed = create_order(&app, customer_id, product_id, warehouse_id).await;
    let confirmed_id = parse_id(&confirmed["id"]);
    app.put(&format!("/api/orders/{confirmed_id}/confirm"))
        .token(admin_token())
        .await
        .assert_ok();
    app.delete(&format!("/api/orders/{confirmed_id}"))
        .token(admin_token())
        .await
        .assert_status(409);
    app.delete(&format!("/api/orders/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
}
