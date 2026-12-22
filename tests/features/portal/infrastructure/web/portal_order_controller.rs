use laravel::db;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::infrastructure::web::{create_customer, create_warehouse, login_customer, portal_fixture};
use crate::support::auth::{admin_id, admin_token};

#[derive(Debug, db::FromRow)]
struct StockRow {
    quantity: f64,
    reserved: f64,
}

#[derive(Debug, db::FromRow)]
struct MovementRow {
    movement_type: String,
    quantity: f64,
}

async fn reset_stock(warehouse_id: Uuid, product_id: Uuid, quantity: f64) {
    let quantity_text = format!("{quantity:.4}");
    db::query!(
        "UPDATE warehouse_stock
         SET quantity = {quantity_text}::text::numeric, reserved = 0
         WHERE warehouse_id = {warehouse_id} AND product_id = {product_id}"
    )
    .update()
    .await
    .expect("reset stock");
}

async fn stock(warehouse_id: Uuid, product_id: Uuid) -> (f64, f64) {
    let row: StockRow = db::query!(
        "SELECT quantity::double precision AS quantity, reserved::double precision AS reserved
         FROM warehouse_stock
         WHERE warehouse_id = {warehouse_id} AND product_id = {product_id}"
    )
    .select_one_as()
    .await
    .expect("read stock")
    .expect("stock row");
    (row.quantity, row.reserved)
}

async fn movements(reference_id: Uuid) -> Vec<MovementRow> {
    db::query!(
        "SELECT movement_type, quantity::double precision AS quantity
         FROM stock_movements
         WHERE reference_id = {reference_id}
         ORDER BY created_at ASC, id ASC"
    )
    .select_as()
    .await
    .expect("movements")
}

#[laravel::test]
async fn order_endpoints_require_portal_customer(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/portal/orders").await.assert_unauthorized();
    app.post("/api/portal/orders")
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/portal/orders/{id}")).await.assert_unauthorized();
    app.put(&format!("/api/portal/orders/{id}"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.patch(&format!("/api/portal/orders/{id}/confirm"))
        .await
        .assert_unauthorized();
    app.patch(&format!("/api/portal/orders/{id}/cancel"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.get("/api/portal/orders")
        .token(admin_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn creates_lists_updates_and_cancels_customer_draft_order(app: Application) {
    let fixture = portal_fixture(&app, "Order").await;
    let line = json!({
        "lines": [{ "productId": fixture.product, "quantity": 2.0, "unitPrice": 25.0 }],
        "notes": "Portal order"
    });

    app.post("/api/portal/orders")
        .token(fixture.token.clone())
        .json(json!({ "lines": [], "notes": null }))
        .await
        .assert_bad_request();
    app.post("/api/portal/orders")
        .token(fixture.token.clone())
        .json(json!({
            "lines": [{ "productId": fixture.product, "quantity": 0.0, "unitPrice": 25.0 }]
        }))
        .await
        .assert_bad_request();

    let created = app
        .post("/api/portal/orders")
        .token(fixture.token.clone())
        .json(line.clone())
        .await;
    created
        .assert_created()
        .assert_json_path("status", "CUSTOMER_DRAFT")
        .assert_json_path("subtotal", 50.0);
    let order_id = created.json()["id"].as_str().unwrap().to_owned();

    app.get("/api/portal/orders")
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", order_id.clone());
    app.get("/api/portal/orders/summary")
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json_path("pendingCount", 1)
        .assert_json_path("totalAmount", 50.0);
    app.get(&format!("/api/portal/orders/{order_id}"))
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json_path("id", order_id.clone());

    app.put(&format!("/api/portal/orders/{order_id}"))
        .token(fixture.token.clone())
        .json(json!({
            "lines": [{ "productId": fixture.product, "quantity": 3.0, "unitPrice": 25.0 }],
            "notes": "Updated order"
        }))
        .await
        .assert_ok()
        .assert_json_path("subtotal", 75.0);

    app.patch(&format!("/api/portal/orders/{order_id}/confirm"))
        .token(fixture.token.clone())
        .await
        .assert_status(409);

    app.patch(&format!("/api/portal/orders/{order_id}/cancel"))
        .token(fixture.token.clone())
        .json(json!({ "reason": " " }))
        .await
        .assert_bad_request();
    app.patch(&format!("/api/portal/orders/{order_id}/cancel"))
        .token(fixture.token.clone())
        .json(json!({ "reason": "Customer changed mind" }))
        .await
        .assert_ok()
        .assert_json_path("status", "CANCELLED");
    app.assert_database_has(
        "notifications",
        json!({
            "user_id": admin_id().to_string(),
            "type": "ORDER_CANCELLED",
            "title_key": "notifications.order_cancelled.title",
            "message_key": "notifications.order_cancelled.message",
            "reference_type": "ORDER",
            "reference_id": order_id.clone(),
            "is_read": false
        }),
    )
    .await;

    app.put(&format!("/api/portal/orders/{order_id}"))
        .token(fixture.token.clone())
        .json(line)
        .await
        .assert_bad_request();
    app.get(&format!("/api/portal/orders/{}", Uuid::new_v4()))
        .token(fixture.token.clone())
        .await
        .assert_not_found();
    app.get("/api/portal/orders/not-a-uuid")
        .token(fixture.token)
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn forbids_operating_another_customers_order(app: Application) {
    let fixture = portal_fixture(&app, "OrderOwner").await;
    let created = app
        .post("/api/portal/orders")
        .token(fixture.token)
        .json(json!({
            "lines": [{ "productId": fixture.product, "quantity": 1.0, "unitPrice": 25.0 }]
        }))
        .await;
    created.assert_created();
    let order_id = created.json()["id"].as_str().unwrap().to_owned();

    let warehouse = create_warehouse(&app, "OrderOther").await;
    let (_other, other_rif) = create_customer(&app, "OrderOtherCustomer", true, &[warehouse]).await;
    let session = login_customer(&app, &other_rif).await;
    let other_token = session["accessToken"].as_str().unwrap().to_owned();

    app.get(&format!("/api/portal/orders/{order_id}"))
        .token(other_token.clone())
        .await
        .assert_forbidden();
    app.put(&format!("/api/portal/orders/{order_id}"))
        .token(other_token.clone())
        .json(json!({
            "lines": [{ "productId": fixture.product, "quantity": 1.0, "unitPrice": 25.0 }]
        }))
        .await
        .assert_forbidden();
    app.patch(&format!("/api/portal/orders/{order_id}/cancel"))
        .token(other_token)
        .json(json!({ "reason": "Not mine" }))
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn portal_order_assigns_reserves_consumes_and_restores_stock(app: Application) {
    let fixture = portal_fixture(&app, "OrderStock").await;
    reset_stock(fixture.warehouse, fixture.product, 20.0).await;

    let created = app
        .post("/api/portal/orders")
        .token(fixture.token.clone())
        .json(json!({
            "lines": [{ "productId": fixture.product, "quantity": 2.0, "unitPrice": 25.0 }]
        }))
        .await;
    created.assert_created();
    let order_id = created.json()["id"].as_str().unwrap().to_owned();
    let order_uuid = Uuid::parse_str(&order_id).expect("order uuid");

    app.put(&format!("/api/orders/{order_id}"))
        .token(admin_token())
        .json(json!({
            "notes": "Stock assigned",
            "lines": [{
                "productId": fixture.product,
                "quantity": 2.0,
                "unitPrice": 25.0,
                "warehouseAllocations": [{ "warehouseId": fixture.warehouse, "allocated": 2.0 }]
            }]
        }))
        .await
        .assert_ok();
    assert_eq!(stock(fixture.warehouse, fixture.product).await, (20.0, 2.0));

    app.patch(&format!("/api/portal/orders/{order_id}/confirm"))
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json_path("status", "CONFIRMED");
    assert_eq!(stock(fixture.warehouse, fixture.product).await, (18.0, 0.0));
    let sale_movements = movements(order_uuid).await;
    assert_eq!(sale_movements.len(), 1);
    assert_eq!(sale_movements[0].movement_type, "SALE_EXIT");
    assert_eq!(sale_movements[0].quantity, 2.0);

    app.patch(&format!("/api/portal/orders/{order_id}/cancel"))
        .token(fixture.token.clone())
        .json(json!({ "reason": "Customer cancelled" }))
        .await
        .assert_ok()
        .assert_json_path("status", "CANCELLED");
    assert_eq!(stock(fixture.warehouse, fixture.product).await, (20.0, 0.0));
    let final_movements = movements(order_uuid).await;
    assert_eq!(final_movements.len(), 2);
    let cancel = final_movements
        .iter()
        .find(|movement| movement.movement_type == "CANCEL_ENTRY")
        .expect("cancel movement");
    assert_eq!(cancel.quantity, 2.0);
}

#[laravel::test]
async fn exposes_credit_status_and_attaches_split_payment_to_draft_order(app: Application) {
    let fixture = portal_fixture(&app, "OrderCredit").await;
    let credit = app
        .get("/api/portal/orders/credit")
        .token(fixture.token.clone())
        .await;
    credit
        .assert_ok()
        .assert_json_path("currentDebt", 100.0);
    assert!(credit.json()["availableCredit"].as_f64().is_some());
    assert!(credit.json()["creditLimit"].as_f64().is_some());
    assert!(credit.json()["balanceInFavor"].as_f64().is_some());
    assert!(credit.json()["pendingOrdersAmount"].as_f64().is_some());

    let created = app
        .post("/api/portal/orders")
        .token(fixture.token.clone())
        .json(json!({
            "lines": [{ "productId": fixture.product, "quantity": 2.0, "unitPrice": 25.0 }]
        }))
        .await;
    created.assert_created();
    let order_id = created.json()["id"].as_str().unwrap().to_owned();

    app.post(&format!("/api/portal/orders/{order_id}/payment"))
        .token(fixture.token.clone())
        .json(json!({
            "amount": 50.0,
            "paymentDate": "2026-12-21",
            "paymentSplits": [
                { "paymentMethodId": fixture.payment_method, "amount": 50.0 }
            ]
        }))
        .await
        .assert_bad_request();

    app.post(&format!("/api/portal/orders/{order_id}/payment"))
        .token(fixture.token.clone())
        .json(json!({
            "amount": 60.0,
            "paymentDate": "2026-12-21",
            "paymentSplits": [
                { "paymentMethodId": fixture.payment_method, "amount": 60.0, "referenceNumber": "ORDER-REF" }
            ]
        }))
        .await
        .assert_bad_request();

    let payment = app
        .post(&format!("/api/portal/orders/{order_id}/payment"))
        .token(fixture.token.clone())
        .json(json!({
            "amount": 50.0,
            "paymentDate": "2026-12-21",
            "paymentSplits": [
                { "paymentMethodId": fixture.payment_method, "amount": 50.0, "referenceNumber": "ORDER-REF" }
            ]
        }))
        .await;
    payment
        .assert_created()
        .assert_json_path("status", "PENDING")
        .assert_json_path("amount", 50.0)
        .assert_json_path("paymentSplits.0.referenceNumber", "ORDER-REF");
    let payment_id = payment.json()["id"].as_str().unwrap().to_owned();
    app.assert_database_has(
        "payments",
        json!({ "id": payment_id, "target_order_id": order_id.clone(), "status": "PENDING" }),
    )
    .await;

    app.get(&format!("/api/portal/orders/{order_id}"))
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json_path("attachedPaymentAmount", 50.0);
}
