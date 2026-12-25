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

async fn setup_confirmed_purchase(app: &Application) -> Value {
    let warehouse = app
        .post("/api/warehouses")
        .token(admin_token())
        .json(json!({
            "code": unique_code("W"),
            "name": unique_name("Warehouse"),
            "address": "Test address"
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
            "addresses": [{ "address": "Main street", "billing": true, "active": true }]
        }))
        .await;
    supplier.assert_created();
    let supplier_id = supplier.json()["id"].as_str().expect("id").to_owned();

    let category_id = create_category(app, &unique_name("ReturnCategory")).await;
    let product = app
        .post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": unique_code("P"),
            "name": unique_name("ReturnProduct"),
            "categoryId": category_id,
            "baseUnit": "UNIT",
            "purchasePrice": 8.5
        }))
        .await;
    product.assert_created();
    let product_id = product.json()["id"].as_str().expect("id").to_owned();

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
    let purchase_id = parse_id(&purchase.json()["id"]);
    app.put(&format!("/api/purchases/{purchase_id}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_ok();
    let detail = app
        .get(&format!("/api/purchases/{purchase_id}"))
        .token(admin_token())
        .await;
    detail.assert_ok();
    detail.json()
}

fn return_payload(purchase: &Value, quantity: f64, subtotal: f64) -> Value {
    let line = &purchase["lines"][0];
    let warehouse_id = line["allocations"][0]["warehouseId"].as_str().expect("warehouse");
    json!({
        "returnType": "MANUAL",
        "reason": "Producto defectuoso",
        "lines": [{
            "purchaseLineId": line["id"].as_str().expect("line id"),
            "productId": line["productId"].as_str().expect("product id"),
            "quantity": quantity,
            "unitCost": 10.0,
            "subtotal": subtotal,
            "allocations": [{ "warehouseId": warehouse_id, "allocated": quantity }]
        }]
    })
}

#[laravel::test]
async fn requires_authentication_for_purchase_return_endpoints(app: Application) {
    let id = Uuid::new_v4();
    app.get(&format!("/api/purchases/{id}/returns"))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/purchases/{id}/returns"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/purchases/{id}/returns/{id}"))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/purchases/{id}/returns/{id}/cancel"))
        .json(json!({ "reason": "Test", "confirmationPassword": "x" }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn creates_lists_gets_and_cancels_purchase_return(app: Application) {
    let purchase = setup_confirmed_purchase(&app).await;
    let purchase_id = parse_id(&purchase["id"]);

    let response = app
        .post(&format!("/api/purchases/{purchase_id}/returns"))
        .token(admin_token())
        .json(return_payload(&purchase, 4.0, 40.0))
        .await;
    response
        .assert_created()
        .assert_json_path("purchaseId", purchase_id.to_string())
        .assert_json_path("returnType", "MANUAL")
        .assert_json_path("reason", "Producto defectuoso")
        .assert_json_path("total", 40.0)
        .assert_json_path("lines.0.quantity", 4.0);
    let body = response.json();
    let return_id = parse_id(&body["id"]);
    assert!(body["returnNumber"].as_str().expect("number").starts_with("PRET-"));

    app.assert_database_has(
        "purchase_returns",
        json!({ "id": return_id.to_string(), "purchase_id": purchase_id.to_string(), "total": 40.0 }),
    )
    .await;
    app.assert_database_has(
        "purchases",
        json!({ "id": purchase_id.to_string(), "returned_total": 40.0, "return_status": "FULLY_RETURNED" }),
    )
    .await;

    app.get(&format!(
        "/api/purchases/{purchase_id}/returns?returnType=MANUAL&search=PRET"
    ))
    .token(admin_token())
    .await
    .assert_ok()
    .assert_json_path("totalElements", 1)
    .assert_json_path("content.0.id", return_id.to_string());

    app.get(&format!("/api/purchases/{purchase_id}/returns/{return_id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("id", return_id.to_string())
        .assert_json_path("lines.0.productId", purchase["lines"][0]["productId"].as_str().unwrap());

    let detail = app
        .get(&format!("/api/purchases/{purchase_id}"))
        .token(admin_token())
        .await;
    detail
        .assert_ok()
        .assert_json_path("returnedTotal", 40.0)
        .assert_json_path("lines.0.returnedQuantity", 4.0);

    let cancel_body = json!({ "reason": "Test cancellation", "confirmationPassword": "49510561Gabriel." });
    app.put(&format!("/api/purchases/{purchase_id}/returns/{return_id}/cancel"))
        .token(admin_token())
        .json(cancel_body.clone())
        .await
        .assert_no_content();
    app.assert_database_has(
        "purchase_returns",
        json!({ "id": return_id.to_string(), "status": "CANCELLED", "cancelled_reason": "Test cancellation" }),
    )
    .await;
    app.assert_database_has(
        "purchases",
        json!({ "id": purchase_id.to_string(), "returned_total": 0.0, "return_status": null }),
    )
    .await;
    app.get(&format!("/api/purchases/{purchase_id}/returns/{return_id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("status", "CANCELLED");
    app.put(&format!("/api/purchases/{purchase_id}/returns/{return_id}/cancel"))
        .token(admin_token())
        .json(cancel_body)
        .await
        .assert_status(409);
    app.get(&format!("/api/purchases/{purchase_id}/returns/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get(&format!("/api/purchases/{}/returns/{return_id}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get(&format!("/api/purchases/{purchase_id}/returns/not-a-uuid"))
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn rejects_invalid_purchase_returns(app: Application) {
    let purchase = setup_confirmed_purchase(&app).await;
    let purchase_id = parse_id(&purchase["id"]);

    let mut payload = return_payload(&purchase, 4.0, 40.0);
    payload["reason"] = json!("   ");
    app.post(&format!("/api/purchases/{purchase_id}/returns"))
        .token(admin_token())
        .json(payload)
        .await
        .assert_bad_request();

    let mut payload = return_payload(&purchase, 5.0, 50.0);
    payload["lines"][0]["allocations"][0]["allocated"] = json!(5.0);
    app.post(&format!("/api/purchases/{purchase_id}/returns"))
        .token(admin_token())
        .json(payload)
        .await
        .assert_bad_request();

    app.post(&format!("/api/purchases/{}/returns", Uuid::new_v4()))
        .token(admin_token())
        .json(return_payload(&purchase, 4.0, 40.0))
        .await
        .assert_not_found();
    app.post("/api/purchases/not-a-uuid/returns")
        .token(admin_token())
        .json(return_payload(&purchase, 4.0, 40.0))
        .await
        .assert_bad_request();

    app.put(&format!("/api/purchases/{purchase_id}/returns/{}/cancel", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "reason": "Missing", "confirmationPassword": "49510561Gabriel." }))
        .await
        .assert_not_found();
    app.put(&format!("/api/purchases/{purchase_id}/returns/not-a-uuid/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Invalid", "confirmationPassword": "49510561Gabriel." }))
        .await
        .assert_bad_request();

    app.put(&format!("/api/purchases/{purchase_id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Cancelada" }))
        .await
        .assert_ok();
    app.post(&format!("/api/purchases/{purchase_id}/returns"))
        .token(admin_token())
        .json(return_payload(&purchase, 1.0, 10.0))
        .await
        .assert_status(409);
}

#[laravel::test]
async fn purchase_detail_includes_returns_and_global_routes_are_available(app: Application) {
    let purchase = setup_confirmed_purchase(&app).await;
    let purchase_id = parse_id(&purchase["id"]);
    let created = app
        .post(&format!("/api/purchases/{purchase_id}/returns"))
        .token(admin_token())
        .json(return_payload(&purchase, 2.0, 20.0))
        .await;
    created.assert_created();
    let return_id = parse_id(&created.json()["id"]);

    let detail = app
        .get(&format!("/api/purchases/{purchase_id}"))
        .token(admin_token())
        .await;
    detail
        .assert_ok()
        .assert_json_path("returns.0.id", return_id.to_string())
        .assert_json_path("returns.0.total", 20.0)
        .assert_json_count_at("returns.0.lines", 1);

    app.get("/api/purchase-returns")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1);
    app.post("/api/purchase-returns")
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_bad_request();
    app.get(&format!("/api/purchase-returns/{return_id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("id", return_id.to_string());
    app.put(&format!("/api/purchase-returns/{}/cancel", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "reason": "Missing", "confirmationPassword": "49510561Gabriel." }))
        .await
        .assert_not_found();
}
