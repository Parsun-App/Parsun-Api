use laravel::testing::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::auth::{admin_token, operator_token};
use crate::support::fixtures::{create_category, unique_name};

fn unique_rif() -> String {
    let digits = (Uuid::new_v4().as_u128() % 100_000_000) as u32;
    format!("J-{digits:08}-0")
}

fn unique_code(prefix: &str) -> String {
    format!("{prefix}{}", &Uuid::new_v4().simple().to_string()[..10])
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

async fn create_supplier(app: &Application) -> Uuid {
    let response = app
        .post("/api/suppliers")
        .token(admin_token())
        .json(json!({
            "legalName": unique_name("Supplier"),
            "type": "JURIDICO",
            "rif": unique_rif(),
            "alias": "Supplier",
            "creditDays": 30,
            "creditLimit": 100000,
            "notes": "Test supplier",
            "emails": [],
            "phones": [],
            "addresses": [{ "address": "Main street", "billing": true, "active": true }]
        }))
        .await;
    response.assert_created();
    parse_id(&response.json()["id"])
}

async fn create_product(app: &Application) -> (Uuid, String) {
    let category_id = create_category(app, &unique_name("PurchaseCategory")).await;
    let name = unique_name("PurchaseProduct");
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
    (parse_id(&response.json()["id"]), name)
}

async fn create_purchase(app: &Application, supplier_id: Uuid, product_id: Uuid, warehouse_id: Uuid) -> Value {
    let response = app
        .post("/api/purchases")
        .token(admin_token())
        .json(json!({
            "supplierId": supplier_id,
            "paymentType": "CASH",
            "issueDate": "2026-12-01",
            "dueDate": "2026-12-31",
            "notes": "Test purchase",
            "lines": [{
                "productId": product_id,
                "quantity": 4,
                "unitCost": 10.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "quantity": 4 }]
            }]
        }))
        .await;
    response.assert_created();
    response.json()
}

#[laravel::test]
async fn requires_authentication_for_purchase_endpoints(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/purchases").await.assert_unauthorized();
    app.get("/api/purchases/products").await.assert_unauthorized();
    app.post("/api/purchases").json(json!({})).await.assert_unauthorized();
    app.get(&format!("/api/purchases/{id}")).await.assert_unauthorized();
    app.put(&format!("/api/purchases/{id}"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/purchases/{id}/fabricate"))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/purchases/{id}/send"))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/purchases/{id}/receive"))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/purchases/{id}/confirm"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/purchases/{id}/cancel"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.delete(&format!("/api/purchases/{id}")).await.assert_unauthorized();
}

#[laravel::test]
async fn creates_purchase_and_persists_lines_allocations_and_sequence(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let supplier_id = create_supplier(&app).await;
    let (product_id, product_name) = create_product(&app).await;

    let response = app
        .post("/api/purchases")
        .token(admin_token())
        .json(json!({
            "supplierId": supplier_id,
            "paymentType": "CREDIT",
            "issueDate": "2026-12-01",
            "notes": "Test purchase",
            "lines": [{
                "productId": product_id,
                "quantity": 4,
                "unitCost": 10.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "quantity": 4 }]
            }]
        }))
        .await;
    response
        .assert_created()
        .assert_json_path("status", "DRAFT")
        .assert_json_path("paymentType", "CREDIT")
        .assert_json_path("supplierId", supplier_id.to_string())
        .assert_json_path("subtotal", 40.0)
        .assert_json_path("balance", 40.0)
        .assert_json_path("lines.0.productName", product_name)
        .assert_json_path("lines.0.allocations.0.warehouseId", warehouse_id.to_string());
    let body = response.json();
    let id = parse_id(&body["id"]);
    let purchase_number = body["purchaseNumber"].as_str().expect("number");
    assert!(purchase_number.starts_with("PUR-2026-"));

    app.assert_database_has(
        "purchases",
        json!({
            "id": id.to_string(),
            "supplier_id": supplier_id.to_string(),
            "status": "DRAFT",
            "payment_type": "CREDIT"
        }),
    )
    .await;
    app.assert_database_has(
        "purchase_lines",
        json!({ "purchase_id": id.to_string(), "product_id": product_id.to_string() }),
    )
    .await;
    app.assert_database_has(
        "purchase_line_allocations",
        json!({ "warehouse_id": warehouse_id.to_string() }),
    )
    .await;
}

#[laravel::test]
async fn rejects_invalid_purchase_creation_payloads(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let supplier_id = create_supplier(&app).await;
    let (product_id, _) = create_product(&app).await;

    app.post("/api/purchases")
        .token(admin_token())
        .json(json!({ "paymentType": "CASH", "lines": [] }))
        .await
        .assert_bad_request();

    app.post("/api/purchases")
        .token(admin_token())
        .json(json!({
            "supplierId": supplier_id,
            "paymentType": "INVALID",
            "lines": [{
                "productId": product_id,
                "quantity": 1,
                "unitCost": 10.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "quantity": 1 }]
            }]
        }))
        .await
        .assert_bad_request();

    app.post("/api/purchases")
        .token(admin_token())
        .json(json!({
            "supplierId": supplier_id,
            "paymentType": "CASH",
            "issueDate": "2026-12-10",
            "dueDate": "2026-12-01",
            "lines": [{
                "productId": product_id,
                "quantity": 1,
                "unitCost": 10.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "quantity": 1 }]
            }]
        }))
        .await
        .assert_bad_request();

    app.post("/api/purchases")
        .token(admin_token())
        .json(json!({
            "supplierId": supplier_id,
            "paymentType": "CASH",
            "lines": [{
                "productId": product_id,
                "quantity": 1,
                "unitCost": 10.0,
                "warehouseAllocations": []
            }]
        }))
        .await
        .assert_bad_request();

    app.post("/api/purchases")
        .token(admin_token())
        .json(json!({
            "supplierId": Uuid::new_v4(),
            "paymentType": "CASH",
            "lines": [{
                "productId": product_id,
                "quantity": 1,
                "unitCost": 10.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "quantity": 1 }]
            }]
        }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn lists_and_gets_purchases_and_products(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let supplier_id = create_supplier(&app).await;
    let (product_id, product_name) = create_product(&app).await;
    let purchase = create_purchase(&app, supplier_id, product_id, warehouse_id).await;
    let id = parse_id(&purchase["id"]);

    app.get(&format!(
        "/api/purchases?supplierId={supplier_id}&status=ALL&search=PUR"
    ))
    .token(admin_token())
    .await
    .assert_ok()
    .assert_json_path("totalElements", 1)
    .assert_json_path("content.0.lineCount", 1);

    app.get(&format!("/api/purchases?supplierId={supplier_id}&action=EDIT"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1);
    app.get(&format!("/api/purchases?supplierId={supplier_id}&action=CANCEL"))
        .token(admin_token())
        .await
        .assert_ok();
    app.get("/api/purchases?action=INVALID")
        .token(admin_token())
        .await
        .assert_bad_request();

    app.get(&format!("/api/purchases/{id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("id", id.to_string())
        .assert_json_path("lines.0.productId", product_id.to_string());
    app.get(&format!("/api/purchases/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get("/api/purchases/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();

    app.get(&format!(
        "/api/purchases/products?search={}",
        product_name.replace(' ', "%20")
    ))
    .token(admin_token())
    .await
    .assert_ok()
    .assert_json_path("totalElements", 1)
    .assert_json_path("content.0.id", product_id.to_string())
    .assert_json_path("content.0.stockItems.0.warehouseId", warehouse_id.to_string());
}

#[laravel::test]
async fn updates_purchase_and_payment_terms(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let supplier_id = create_supplier(&app).await;
    let (product_id, _) = create_product(&app).await;
    let purchase = create_purchase(&app, supplier_id, product_id, warehouse_id).await;
    let id = parse_id(&purchase["id"]);

    app.put(&format!("/api/purchases/{id}"))
        .token(admin_token())
        .json(json!({
            "notes": "Updated purchase",
            "paymentType": "CREDIT",
            "issueDate": "2026-12-02",
            "dueDate": "2027-01-01",
            "lines": [{
                "productId": product_id,
                "quantity": 5,
                "unitCost": 12.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "quantity": 5 }]
            }]
        }))
        .await
        .assert_ok()
        .assert_json_path("notes", "Updated purchase")
        .assert_json_path("paymentType", "CREDIT")
        .assert_json_path("subtotal", 60.0)
        .assert_json_path("issueDate", "2026-12-02")
        .assert_json_path("dueDate", "2027-01-01");

    app.assert_database_has(
        "purchases",
        json!({ "id": id.to_string(), "notes": "Updated purchase", "payment_type": "CREDIT" }),
    )
    .await;

    app.put(&format!("/api/purchases/{}", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "notes": "x", "lines": [] }))
        .await
        .assert_not_found();
}

#[laravel::test]
async fn advances_purchase_fulfillment_stages(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let supplier_id = create_supplier(&app).await;
    let (product_id, _) = create_product(&app).await;
    let purchase = create_purchase(&app, supplier_id, product_id, warehouse_id).await;
    let id = parse_id(&purchase["id"]);

    app.put(&format!("/api/purchases/{id}/fabricate"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("status", "MANUFACTURING");
    app.put(&format!("/api/purchases/{id}/fabricate"))
        .token(admin_token())
        .await
        .assert_status(409);
    app.put(&format!("/api/purchases/{id}/send"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("status", "SENT");
    app.put(&format!("/api/purchases/{id}/receive"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("status", "RECEIVING");

    app.assert_database_has("purchases", json!({ "id": id.to_string(), "status": "RECEIVING" }))
        .await;
    app.put(&format!("/api/purchases/{}/send", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
}

#[laravel::test]
async fn confirms_cash_purchase_and_adds_stock(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let supplier_id = create_supplier(&app).await;
    let (product_id, _) = create_product(&app).await;
    let purchase = create_purchase(&app, supplier_id, product_id, warehouse_id).await;
    let id = parse_id(&purchase["id"]);

    app.put(&format!("/api/purchases/{id}/confirm"))
        .token(operator_token())
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json_path("status", "PAID");

    app.assert_database_has("purchases", json!({ "id": id.to_string(), "status": "PAID" }))
        .await;
    app.assert_database_has(
        "warehouse_stock",
        json!({ "warehouse_id": warehouse_id.to_string(), "product_id": product_id.to_string() }),
    )
    .await;
    app.assert_database_has(
        "stock_movements",
        json!({ "reference_id": id.to_string(), "movement_type": "ENTRY" }),
    )
    .await;

    app.put(&format!("/api/purchases/{id}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_status(409);
    app.put(&format!("/api/purchases/{}/confirm", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_not_found();
}

#[laravel::test]
async fn confirms_credit_purchase_when_supplier_credit_is_available(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let supplier_id = create_supplier(&app).await;
    let (product_id, _) = create_product(&app).await;
    let purchase = app
        .post("/api/purchases")
        .token(admin_token())
        .json(json!({
            "supplierId": supplier_id,
            "paymentType": "CREDIT",
            "issueDate": "2026-12-01",
            "lines": [{
                "productId": product_id,
                "quantity": 2,
                "unitCost": 10.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "quantity": 2 }]
            }]
        }))
        .await;
    purchase.assert_created();
    let id = parse_id(&purchase.json()["id"]);

    app.put(&format!("/api/purchases/{id}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json_path("status", "CONFIRMED");
    app.assert_database_has("purchases", json!({ "id": id.to_string(), "status": "CONFIRMED" }))
        .await;
}

#[laravel::test]
async fn cancels_purchase_and_reverses_stock_when_confirmed(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let supplier_id = create_supplier(&app).await;
    let (product_id, _) = create_product(&app).await;
    let purchase = app
        .post("/api/purchases")
        .token(admin_token())
        .json(json!({
            "supplierId": supplier_id,
            "paymentType": "CREDIT",
            "issueDate": "2026-12-01",
            "lines": [{
                "productId": product_id,
                "quantity": 4,
                "unitCost": 10.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "quantity": 4 }]
            }]
        }))
        .await;
    purchase.assert_created();
    let id = parse_id(&purchase.json()["id"]);

    app.put(&format!("/api/purchases/{id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "  " }))
        .await
        .assert_bad_request();

    app.put(&format!("/api/purchases/{id}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_ok();

    app.put(&format!("/api/purchases/{id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Proveedor cancelo" }))
        .await
        .assert_ok()
        .assert_json_path("status", "CANCELLED")
        .assert_json_path("cancelledReason", "Proveedor cancelo");

    app.assert_database_has(
        "purchases",
        json!({ "id": id.to_string(), "status": "CANCELLED", "cancelled_reason": "Proveedor cancelo" }),
    )
    .await;
    app.assert_database_has(
        "stock_movements",
        json!({ "reference_id": id.to_string(), "movement_type": "CANCEL_ENTRY" }),
    )
    .await;

    app.put(&format!("/api/purchases/{}/cancel", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "reason": "x" }))
        .await
        .assert_not_found();
}

#[laravel::test]
async fn deletes_draft_purchase_and_rejects_non_draft(app: Application) {
    let warehouse_id = create_warehouse(&app).await;
    let supplier_id = create_supplier(&app).await;
    let (product_id, _) = create_product(&app).await;
    let draft = create_purchase(&app, supplier_id, product_id, warehouse_id).await;
    let draft_id = parse_id(&draft["id"]);

    app.delete(&format!("/api/purchases/{draft_id}"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.get(&format!("/api/purchases/{draft_id}"))
        .token(admin_token())
        .await
        .assert_not_found();
    app.assert_database_missing("purchases", json!({ "id": draft_id.to_string() }))
        .await;

    let sent = create_purchase(&app, supplier_id, product_id, warehouse_id).await;
    let sent_id = parse_id(&sent["id"]);
    app.put(&format!("/api/purchases/{sent_id}/send"))
        .token(admin_token())
        .await
        .assert_ok();
    app.delete(&format!("/api/purchases/{sent_id}"))
        .token(admin_token())
        .await
        .assert_status(409);
    app.delete(&format!("/api/purchases/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
}
