use laravel::db;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::invoices::{SalesFixture, create_sales_fixture, parse_uuid};
use crate::support::auth::admin_token;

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

async fn reset_stock(fixture: &SalesFixture, quantity: f64) {
    let warehouse_id = fixture.warehouse_id;
    let product_id = fixture.product_id;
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

async fn stock(fixture: &SalesFixture) -> (f64, f64) {
    let warehouse_id = fixture.warehouse_id;
    let product_id = fixture.product_id;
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

fn order_payload(fixture: &SalesFixture, quantity: f64) -> Value {
    json!({
        "customerId": fixture.customer_id,
        "notes": "Stock lifecycle",
        "lines": [{
            "productId": fixture.product_id,
            "quantity": quantity,
            "unitPrice": 10.0,
            "warehouseAllocations": [{ "warehouseId": fixture.warehouse_id, "allocated": quantity }]
        }]
    })
}

fn quote_payload(fixture: &SalesFixture, quantity: f64) -> Value {
    json!({
        "customerId": fixture.customer_id,
        "expiryDate": "2099-12-31",
        "notes": "Stock lifecycle",
        "lines": [{
            "productId": fixture.product_id,
            "quantity": quantity,
            "unitPrice": 10.0,
            "warehouseAllocations": [{ "warehouseId": fixture.warehouse_id, "allocatedQuantity": quantity }]
        }]
    })
}

fn invoice_payload(fixture: &SalesFixture, quantity: f64) -> Value {
    json!({
        "customerId": fixture.customer_id,
        "paymentType": "CREDIT",
        "notes": "Stock lifecycle",
        "lines": [{
            "productId": fixture.product_id,
            "quantity": quantity,
            "unitPrice": 10.0,
            "warehouseAllocations": [{ "warehouseId": fixture.warehouse_id, "allocated": quantity }]
        }]
    })
}

#[laravel::test]
async fn order_reserves_consumes_and_restores_stock(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    reset_stock(&fixture, 10.0).await;

    let created = app
        .post("/api/orders")
        .token(admin_token())
        .json(order_payload(&fixture, 4.0))
        .await;
    created.assert_created();
    let order_id = parse_uuid(&created.json()["id"], "order id");
    assert_eq!(stock(&fixture).await, (10.0, 4.0));

    app.post("/api/orders")
        .token(admin_token())
        .json(order_payload(&fixture, 7.0))
        .await
        .assert_status(409);
    assert_eq!(stock(&fixture).await, (10.0, 4.0));

    app.put(&format!("/api/orders/{order_id}/confirm"))
        .token(admin_token())
        .await
        .assert_ok();
    assert_eq!(stock(&fixture).await, (6.0, 0.0));
    let sale_movements = movements(order_id).await;
    assert_eq!(sale_movements.len(), 1);
    assert_eq!(sale_movements[0].movement_type, "SALE_EXIT");
    assert_eq!(sale_movements[0].quantity, 4.0);

    app.put(&format!("/api/orders/{order_id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Customer cancelled" }))
        .await
        .assert_ok();
    assert_eq!(stock(&fixture).await, (10.0, 0.0));
    let cancel_movements = movements(order_id).await;
    assert_eq!(cancel_movements.len(), 2);
    let cancel = cancel_movements
        .iter()
        .find(|movement| movement.movement_type == "CANCEL_ENTRY")
        .expect("cancel movement");
    assert_eq!(cancel.quantity, 4.0);
}

#[laravel::test]
async fn draft_order_update_and_cancel_only_move_reserved_stock(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    reset_stock(&fixture, 10.0).await;

    let created = app
        .post("/api/orders")
        .token(admin_token())
        .json(order_payload(&fixture, 4.0))
        .await;
    created.assert_created();
    let order_id = parse_uuid(&created.json()["id"], "order id");
    assert_eq!(stock(&fixture).await, (10.0, 4.0));

    app.put(&format!("/api/orders/{order_id}"))
        .token(admin_token())
        .json(json!({
            "notes": "Updated stock",
            "lines": [{
                "productId": fixture.product_id,
                "quantity": 3.0,
                "unitPrice": 10.0,
                "warehouseAllocations": [{ "warehouseId": fixture.warehouse_id, "allocated": 3.0 }]
            }]
        }))
        .await
        .assert_ok();
    assert_eq!(stock(&fixture).await, (10.0, 3.0));

    app.delete(&format!("/api/orders/{order_id}"))
        .token(admin_token())
        .await
        .assert_no_content();
    assert_eq!(stock(&fixture).await, (10.0, 0.0));
    assert!(movements(order_id).await.is_empty());
}

#[laravel::test]
async fn quote_to_order_transfers_reservation_and_invoice_does_not_duplicate_exit(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    reset_stock(&fixture, 10.0).await;

    let quote = app
        .post("/api/quotes")
        .token(admin_token())
        .json(quote_payload(&fixture, 2.0))
        .await;
    quote.assert_created();
    let quote_id = parse_uuid(&quote.json()["id"], "quote id");
    assert_eq!(stock(&fixture).await, (10.0, 0.0));

    let converted = app
        .post(&format!("/api/quotes/{quote_id}/convert-to-order"))
        .token(admin_token())
        .await;
    converted.assert_created();
    let order_id = parse_uuid(&converted.json()["orderId"], "order id");
    assert_eq!(stock(&fixture).await, (10.0, 2.0));

    app.put(&format!("/api/orders/{order_id}/confirm"))
        .token(admin_token())
        .await
        .assert_ok();
    assert_eq!(stock(&fixture).await, (8.0, 0.0));
    let order_movements = movements(order_id).await;
    assert_eq!(order_movements.len(), 1);
    assert_eq!(order_movements[0].movement_type, "SALE_EXIT");
    assert_eq!(order_movements[0].quantity, 2.0);

    let invoiced = app
        .post(&format!("/api/orders/{order_id}/convert-to-invoice"))
        .token(admin_token())
        .json(json!({ "paymentType": "CASH" }))
        .await;
    invoiced.assert_ok();
    let invoice_id = parse_uuid(&invoiced.json()["invoiceId"], "invoice id");
    assert_eq!(stock(&fixture).await, (8.0, 0.0));
    assert_eq!(movements(order_id).await.len(), 1);
    assert!(movements(invoice_id).await.is_empty());
}

#[laravel::test]
async fn quote_drafts_do_not_reserve_or_move_stock(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    reset_stock(&fixture, 10.0).await;

    let created = app
        .post("/api/quotes")
        .token(admin_token())
        .json(quote_payload(&fixture, 2.0))
        .await;
    created.assert_created();
    let quote_id = parse_uuid(&created.json()["id"], "quote id");
    assert_eq!(stock(&fixture).await, (10.0, 0.0));

    app.put(&format!("/api/quotes/{quote_id}"))
        .token(admin_token())
        .json(json!({
            "notes": "Updated quote",
            "lines": [{
                "productId": fixture.product_id,
                "quantity": 4.0,
                "unitPrice": 10.0,
                "warehouseAllocations": [{ "warehouseId": fixture.warehouse_id, "allocatedQuantity": 4.0 }]
            }]
        }))
        .await
        .assert_ok();
    assert_eq!(stock(&fixture).await, (10.0, 0.0));

    app.put(&format!("/api/quotes/{quote_id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "No sale" }))
        .await
        .assert_ok();
    assert_eq!(stock(&fixture).await, (10.0, 0.0));
    assert!(movements(quote_id).await.is_empty());

    let draft = app
        .post("/api/quotes")
        .token(admin_token())
        .json(quote_payload(&fixture, 2.0))
        .await;
    draft.assert_created();
    let draft_id = parse_uuid(&draft.json()["id"], "draft quote id");
    app.delete(&format!("/api/quotes/{draft_id}"))
        .token(admin_token())
        .await
        .assert_no_content();
    assert_eq!(stock(&fixture).await, (10.0, 0.0));
    assert!(movements(draft_id).await.is_empty());
}

#[laravel::test]
async fn quote_to_invoice_consumes_stock_with_invoice_reference(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    reset_stock(&fixture, 10.0).await;

    let quote = app
        .post("/api/quotes")
        .token(admin_token())
        .json(quote_payload(&fixture, 2.0))
        .await;
    quote.assert_created();
    let quote_id = parse_uuid(&quote.json()["id"], "quote id");
    assert_eq!(stock(&fixture).await, (10.0, 0.0));

    let invoiced = app
        .post(&format!("/api/quotes/{quote_id}/convert-to-invoice"))
        .token(admin_token())
        .json(json!({ "paymentType": "CASH" }))
        .await;
    invoiced.assert_created();
    let invoice_id = parse_uuid(&invoiced.json()["invoiceId"], "invoice id");
    assert_eq!(stock(&fixture).await, (8.0, 0.0));
    let invoice_movements = movements(invoice_id).await;
    assert_eq!(invoice_movements.len(), 1);
    assert_eq!(invoice_movements[0].movement_type, "SALE_EXIT");
    assert_eq!(invoice_movements[0].quantity, 2.0);
}

#[laravel::test]
async fn direct_invoice_reserves_consumes_returns_and_restores_stock(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    reset_stock(&fixture, 10.0).await;

    let created = app
        .post("/api/invoices")
        .token(admin_token())
        .json(invoice_payload(&fixture, 2.0))
        .await;
    created.assert_created();
    let invoice = created.json();
    let invoice_id = parse_uuid(&invoice["id"], "invoice id");
    let line_id = parse_uuid(&invoice["lines"][0]["id"], "invoice line id");
    assert_eq!(stock(&fixture).await, (10.0, 2.0));

    app.put(&format!("/api/invoices/{invoice_id}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_ok();
    assert_eq!(stock(&fixture).await, (8.0, 0.0));
    let invoice_movements = movements(invoice_id).await;
    assert_eq!(invoice_movements.len(), 1);
    assert_eq!(invoice_movements[0].movement_type, "SALE_EXIT");
    assert_eq!(invoice_movements[0].quantity, 2.0);

    let returned = app
        .post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(json!({
            "returnType": "MANUAL",
            "reason": "Damaged",
            "lines": [{
                "invoiceLineId": line_id,
                "productId": fixture.product_id,
                "quantity": 1.0,
                "unitPrice": 10.0,
                "subtotal": 10.0,
                "allocations": [{ "warehouseId": fixture.warehouse_id, "allocated": 1.0 }]
            }]
        }))
        .await;
    returned.assert_created();
    let return_id = parse_uuid(&returned.json()["id"], "return id");
    assert_eq!(stock(&fixture).await, (9.0, 0.0));
    let return_movements = movements(return_id).await;
    assert_eq!(return_movements.len(), 1);
    assert_eq!(return_movements[0].movement_type, "RETURN_ENTRY");
    assert_eq!(return_movements[0].quantity, 1.0);

    app.put(&format!("/api/invoices/{invoice_id}/returns/{return_id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Cancel return", "confirmationPassword": "49510561Gabriel." }))
        .await
        .assert_no_content();
    assert_eq!(stock(&fixture).await, (8.0, 0.0));

    app.put(&format!("/api/invoices/{invoice_id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Customer cancelled" }))
        .await
        .assert_ok();
    assert_eq!(stock(&fixture).await, (10.0, 0.0));
    let invoice_movements = movements(invoice_id).await;
    assert_eq!(invoice_movements.len(), 2);
    let cancel = invoice_movements
        .iter()
        .find(|movement| movement.movement_type == "CANCEL_ENTRY")
        .expect("cancel movement");
    assert_eq!(cancel.quantity, 2.0);
}
