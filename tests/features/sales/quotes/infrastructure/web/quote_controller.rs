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

async fn create_warehouse(app: &Application) -> Uuid {
    let response = app
        .post("/api/warehouses")
        .token(admin_token())
        .json(json!({
            "code": unique_code("W"),
            "name": unique_name("Warehouse"),
            "address": "Test address",
            "postalCode": "0000"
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
    let category_id = create_category(app, &unique_name("QuoteCategory")).await;
    let name = unique_name("QuoteProduct");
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

fn parse_id(raw: &Value) -> Uuid {
    Uuid::parse_str(raw.as_str().expect("uuid string")).expect("valid uuid")
}

async fn create_quote(app: &Application, customer_id: Uuid, product_id: Uuid, warehouse_id: Uuid) -> Value {
    let response = app
        .post("/api/quotes")
        .token(admin_token())
        .json(json!({
            "customerId": customer_id,
            "expiryDate": "2026-12-31",
            "notes": "Test quote",
            "lines": [{
                "productId": product_id,
                "quantity": 2,
                "unitPrice": 25.5,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "allocatedQuantity": 2 }]
            }]
        }))
        .await;
    response.assert_created();
    response.json()
}

#[laravel::test]
async fn requires_authentication_for_quote_endpoints(app: Application) {
    app.get("/api/quotes").await.assert_unauthorized();
    app.post("/api/quotes").json(json!({})).await.assert_unauthorized();
    app.get("/api/quotes/warehouses?customerId=00000000-0000-0000-0000-000000000000")
        .await
        .assert_unauthorized();
    let id = Uuid::new_v4();
    app.get(&format!("/api/quotes/{id}")).await.assert_unauthorized();
    app.put(&format!("/api/quotes/{id}"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.delete(&format!("/api/quotes/{id}")).await.assert_unauthorized();
    app.put(&format!("/api/quotes/{id}/cancel"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/quotes/{id}/convert-to-order"))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/quotes/{id}/convert-to-invoice"))
        .json(json!({}))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn creates_quote_and_persists_lines_allocations_and_sequence(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, product_name) = create_product(&app).await;

    let response = app
        .post("/api/quotes")
        .token(admin_token())
        .json(json!({
            "customerId": customer_id,
            "expiryDate": "2026-12-31",
            "notes": "Test quote",
            "lines": [{
                "productId": product_id,
                "quantity": 2,
                "unitPrice": 25.5,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "allocatedQuantity": 2 }]
            }]
        }))
        .await;

    response
        .assert_created()
        .assert_json_path("status", "DRAFT")
        .assert_json_path("subtotal", 51.0)
        .assert_json_path("customerId", customer_id.to_string())
        .assert_json_path("lines.0.productName", product_name)
        .assert_json_path("lines.0.allocations.0.warehouseId", warehouse_id.to_string());
    let body = response.json();
    let id = parse_id(&body["id"]);
    let quote_number = body["quoteNumber"].as_str().expect("quote number");
    assert!(quote_number.starts_with("PRE-"));

    app.assert_database_has(
        "quotes",
        json!({
            "id": id.to_string(),
            "customer_id": customer_id.to_string(),
            "status": "DRAFT",
            "notes": "Test quote"
        }),
    )
    .await;
    app.assert_database_has(
        "quote_lines",
        json!({ "quote_id": id.to_string(), "product_id": product_id.to_string() }),
    )
    .await;
    app.assert_database_has(
        "quote_allocations",
        json!({ "quote_id": id.to_string(), "warehouse_id": warehouse_id.to_string() }),
    )
    .await;
}

#[laravel::test]
async fn admin_creates_and_operator_lists_quotes(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;

    let response = app
        .post("/api/quotes")
        .token(admin_token())
        .json(json!({
            "customerId": customer_id,
            "notes": "Operator quote",
            "lines": [{
                "productId": product_id,
                "quantity": 1,
                "unitPrice": 10.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "allocatedQuantity": 1 }]
            }]
        }))
        .await;
    response.assert_created();

    app.get(&format!("/api/quotes?customerId={customer_id}&status=ALL"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1);
}

#[laravel::test]
async fn rejects_invalid_quote_creation_payloads(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;

    app.post("/api/quotes")
        .token(admin_token())
        .json(json!({ "notes": "missing customer" }))
        .await
        .assert_bad_request();

    app.post("/api/quotes")
        .token(admin_token())
        .json(json!({
            "customerId": customer_id,
            "lines": [{
                "productId": product_id,
                "quantity": 2,
                "unitPrice": 10.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "allocatedQuantity": 1 }]
            }]
        }))
        .await
        .assert_bad_request();

    app.post("/api/quotes")
        .token(admin_token())
        .json(json!({
            "customerId": customer_id,
            "lines": [{
                "productId": Uuid::new_v4(),
                "quantity": 1,
                "unitPrice": 10.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "allocatedQuantity": 1 }]
            }]
        }))
        .await
        .assert_bad_request();

    app.post("/api/quotes")
        .token(admin_token())
        .json(json!({
            "customerId": customer_id,
            "lines": [{
                "productId": product_id,
                "quantity": 1,
                "unitPrice": 10.0,
                "warehouseAllocations": []
            }]
        }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn gets_quote_detail_and_handles_missing_or_invalid_id(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;
    let quote = create_quote(&app, customer_id, product_id, warehouse_id).await;
    let id = parse_id(&quote["id"]);

    app.get(&format!("/api/quotes/{id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("id", id.to_string())
        .assert_json_path("lines.0.productId", product_id.to_string());

    app.get(&format!("/api/quotes/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get("/api/quotes/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn lists_quotes_with_filters_and_actions(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;
    create_quote(&app, customer_id, product_id, warehouse_id).await;

    app.get(&format!("/api/quotes?customerId={customer_id}&status=DRAFT&search=PRE"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.stockAssigned", true);

    app.get(&format!("/api/quotes?customerId={customer_id}&action=EDIT"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1);

    app.get(&format!("/api/quotes?customerId={customer_id}&action=DELETE"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1);

    app.get("/api/quotes?action=INVALID")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn updates_draft_quote_and_persists_changes(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;
    let quote = create_quote(&app, customer_id, product_id, warehouse_id).await;
    let id = parse_id(&quote["id"]);

    app.put(&format!("/api/quotes/{id}"))
        .token(admin_token())
        .json(json!({
            "expiryDate": "2027-01-15",
            "notes": "Updated notes",
            "lines": [{
                "productId": product_id,
                "quantity": 3,
                "unitPrice": 20.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "allocatedQuantity": 3 }]
            }]
        }))
        .await
        .assert_ok()
        .assert_json_path("subtotal", 60.0)
        .assert_json_path("notes", "Test quote")
        .assert_json_path("expiryDate", "2026-12-31");

    app.assert_database_has("quotes", json!({ "id": id.to_string(), "notes": "Test quote" }))
        .await;
    app.assert_database_has(
        "quote_lines",
        json!({ "quote_id": id.to_string(), "product_id": product_id.to_string(), "quantity": 3 }),
    )
    .await;

    app.put(&format!("/api/quotes/{}", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "notes": "x", "lines": [] }))
        .await
        .assert_not_found();
}

#[laravel::test]
async fn cancels_quote_and_rejects_blank_reason_or_locked_quote(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;
    let quote = create_quote(&app, customer_id, product_id, warehouse_id).await;
    let id = parse_id(&quote["id"]);

    app.put(&format!("/api/quotes/{id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "   " }))
        .await
        .assert_bad_request();

    app.put(&format!("/api/quotes/{id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Cliente desistio" }))
        .await
        .assert_ok();

    app.assert_database_has(
        "quotes",
        json!({ "id": id.to_string(), "status": "CANCELLED", "cancelled_reason": "Cliente desistio" }),
    )
    .await;
    app.get(&format!("/api/quotes/{id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("status", "CANCELLED")
        .assert_json_path("cancelledReason", "Cliente desistio");

    app.put(&format!("/api/quotes/{id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Otra vez" }))
        .await
        .assert_status(409);
    app.put(&format!("/api/quotes/{id}"))
        .token(admin_token())
        .json(json!({ "notes": "locked", "lines": [] }))
        .await
        .assert_status(409);
    app.put(&format!("/api/quotes/{}/cancel", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "reason": "x" }))
        .await
        .assert_not_found();
}

#[laravel::test]
async fn deletes_draft_quote_and_rejects_locked_deletion(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;
    let draft = create_quote(&app, customer_id, product_id, warehouse_id).await;
    let draft_id = parse_id(&draft["id"]);

    app.delete(&format!("/api/quotes/{draft_id}"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.get(&format!("/api/quotes/{draft_id}"))
        .token(admin_token())
        .await
        .assert_not_found();
    app.assert_database_missing("quotes", json!({ "id": draft_id.to_string() }))
        .await;

    let cancelled = create_quote(&app, customer_id, product_id, warehouse_id).await;
    let cancelled_id = parse_id(&cancelled["id"]);
    app.put(&format!("/api/quotes/{cancelled_id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "motivo" }))
        .await
        .assert_ok();
    app.delete(&format!("/api/quotes/{cancelled_id}"))
        .token(admin_token())
        .await
        .assert_status(409);
}

#[laravel::test]
async fn converts_quote_to_order_and_persists_order(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;
    let quote = create_quote(&app, customer_id, product_id, warehouse_id).await;
    let id = parse_id(&quote["id"]);

    let response = app
        .post(&format!("/api/quotes/{id}/convert-to-order"))
        .token(admin_token())
        .await;
    response
        .assert_created()
        .assert_json_path("quoteId", id.to_string())
        .assert_json_path("quoteNumber", quote["quoteNumber"].as_str().unwrap());
    let order_id = parse_id(&response.json()["orderId"]);
    let order_number = response.json()["orderNumber"]
        .as_str()
        .expect("order number")
        .to_owned();
    assert!(order_number.starts_with("ORD-"));

    app.assert_database_has(
        "quotes",
        json!({ "id": id.to_string(), "status": "CONVERTED_TO_ORDER", "order_number": order_number }),
    )
    .await;
    app.assert_database_has(
        "orders",
        json!({ "id": order_id.to_string(), "customer_id": customer_id.to_string(), "status": "DRAFT" }),
    )
    .await;
    app.assert_database_has(
        "order_lines",
        json!({ "order_id": order_id.to_string(), "product_id": product_id.to_string() }),
    )
    .await;

    app.post(&format!("/api/quotes/{id}/convert-to-order"))
        .token(admin_token())
        .await
        .assert_status(409);
    app.post(&format!("/api/quotes/{}/convert-to-order", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
}

#[laravel::test]
async fn converts_quote_to_invoice_cash_and_credit(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;
    let (product_id, _) = create_product(&app).await;

    let cash_quote = create_quote(&app, customer_id, product_id, warehouse_id).await;
    let cash_id = parse_id(&cash_quote["id"]);
    let response = app
        .post(&format!("/api/quotes/{cash_id}/convert-to-invoice"))
        .token(admin_token())
        .json(json!({ "paymentType": "CASH", "issueDate": "2026-12-16" }))
        .await;
    response
        .assert_created()
        .assert_json_path("quoteId", cash_id.to_string());
    let invoice_id = parse_id(&response.json()["invoiceId"]);
    app.assert_database_has(
        "invoices",
        json!({ "id": invoice_id.to_string(), "status": "PAID", "payment_type": "CASH" }),
    )
    .await;
    app.assert_database_has(
        "quotes",
        json!({ "id": cash_id.to_string(), "status": "CONVERTED_TO_INVOICE" }),
    )
    .await;
    app.assert_database_has(
        "invoice_quote_links",
        json!({ "invoice_id": invoice_id.to_string(), "quote_id": cash_id.to_string() }),
    )
    .await;

    app.post(&format!("/api/quotes/{cash_id}/convert-to-invoice"))
        .token(admin_token())
        .json(json!({ "paymentType": "CASH" }))
        .await
        .assert_status(409);

    let credit_quote = create_quote(&app, customer_id, product_id, warehouse_id).await;
    let credit_id = parse_id(&credit_quote["id"]);
    let response = app
        .post(&format!("/api/quotes/{credit_id}/convert-to-invoice"))
        .token(admin_token())
        .json(json!({ "paymentType": "CREDIT", "issueDate": "2026-12-16" }))
        .await;
    response.assert_created();
    let credit_invoice_id = parse_id(&response.json()["invoiceId"]);
    app.assert_database_has(
        "invoices",
        json!({ "id": credit_invoice_id.to_string(), "status": "PENDING_PAYMENT", "payment_type": "CREDIT" }),
    )
    .await;

    let invalid_quote = create_quote(&app, customer_id, product_id, warehouse_id).await;
    let invalid_id = parse_id(&invalid_quote["id"]);
    app.post(&format!("/api/quotes/{invalid_id}/convert-to-invoice"))
        .token(admin_token())
        .json(json!({ "paymentType": "OTHER" }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/quotes/{}/convert-to-invoice", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "paymentType": "CASH" }))
        .await
        .assert_not_found();
}

#[laravel::test]
async fn lists_warehouses_available_for_customer_quotes(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let customer_id = create_customer(&app, warehouse_id).await;

    app.get(&format!("/api/quotes/warehouses?customerId={customer_id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.id", warehouse_id.to_string());

    app.get(&format!("/api/quotes/warehouses?customerId={}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_count(0);
}
