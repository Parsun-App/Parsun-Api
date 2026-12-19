use laravel::db;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_token, operator_token};
use crate::support::fixtures::unique_name;
use crate::warehouses::{create_test_product, create_warehouse_fixture};

const OPERATOR_ROLE_ID: &str = "19d7455a-2972-3fa1-9e65-bb41a3c313af";

async fn grant_operator_permission(action: &str) {
    let role_id = Uuid::parse_str(OPERATOR_ROLE_ID).expect("role id");
    let module = "INVENTORY_WAREHOUSES";
    let action = action.to_owned();
    db::query!(
        "INSERT INTO auth_role_permissions (role_id, module, action)
         VALUES ({role_id}, {module}, {action}) ON CONFLICT DO NOTHING"
    )
    .insert()
    .await
    .expect("grant operator permission");
}

async fn new_warehouse(app: &Application) -> Uuid {
    create_warehouse_fixture(
        app,
        &unique_name("StockWebWH").replace(' ', "-"),
        &unique_name("Stock Web Warehouse"),
    )
    .await
}

async fn new_product(app: &Application) -> Uuid {
    create_test_product(app, "StockWeb").await
}

async fn deactivate_warehouse(app: &Application, id: Uuid) {
    app.put(&format!("/api/warehouses/{id}"))
        .token(admin_token())
        .json(json!({
            "name": unique_name("Inactive Warehouse"),
            "address": "Calle 1",
            "active": false
        }))
        .await
        .assert_ok();
}

async fn enter(app: &Application, warehouse_id: Uuid, product_id: Uuid, quantity: i64) {
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({
            "items": [{ "productId": product_id.to_string(), "quantity": quantity }]
        }))
        .await
        .assert_created();
}

#[laravel::test]
async fn warehouse_stock_endpoints_require_authentication(app: Application) {
    let id = Uuid::new_v4();
    app.get(&format!("/api/warehouses/{id}/stock"))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/warehouses/{id}/stock/entry"))
        .json(json!({ "items": [] }))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/warehouses/{id}/stock/exit"))
        .json(json!({ "items": [] }))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/warehouses/{id}/stock/adjustment"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/warehouses/{id}/stock/transfer"))
        .json(json!({}))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn gets_paginated_warehouse_stock(app: Application) {
    let warehouse_id = new_warehouse(&app).await;
    let product_id = new_product(&app).await;
    enter(&app, warehouse_id, product_id, 6).await;

    let response = app
        .get(&format!("/api/warehouses/{warehouse_id}/stock?page=0&size=10"))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_count_at("content", 1)
        .assert_json_path("content.0.productId", product_id.to_string())
        .assert_json_path("content.0.warehouseId", warehouse_id.to_string())
        .assert_json_path("content.0.quantity", 6.0)
        .assert_json_path("content.0.minimumStock", 0.0);

    app.get(&format!("/api/warehouses/{}/stock", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get("/api/warehouses/not-a-uuid/stock")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn entry_adds_stock_and_records_movement(app: Application) {
    let warehouse_id = new_warehouse(&app).await;
    let product_id = new_product(&app).await;

    let response = app
        .post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({
            "items": [{
                "productId": product_id.to_string(),
                "quantity": 12,
                "notes": "Initial load"
            }]
        }))
        .await;
    response
        .assert_created()
        .assert_json_count(1)
        .assert_json_path("0.movementType", "ENTRY")
        .assert_json_path("0.quantity", 12.0)
        .assert_json_path("0.newStock", 12.0)
        .assert_json_path("0.notes", "Initial load")
        .assert_json_path("0.referenceType", "MANUAL");

    app.assert_database_has(
        "warehouse_stock",
        json!({
            "warehouse_id": warehouse_id.to_string(),
            "product_id": product_id.to_string(),
            "quantity": 12
        }),
    )
    .await;
    app.assert_database_has(
        "stock_movements",
        json!({
            "warehouse_id": warehouse_id.to_string(),
            "product_id": product_id.to_string(),
            "movement_type": "ENTRY",
            "quantity": 12,
            "new_stock": 12
        }),
    )
    .await;

    enter(&app, warehouse_id, product_id, 3).await;
    app.assert_database_has(
        "warehouse_stock",
        json!({
            "warehouse_id": warehouse_id.to_string(),
            "product_id": product_id.to_string(),
            "quantity": 15
        }),
    )
    .await;
}

#[laravel::test]
async fn entry_validates_payload_warehouse_and_product(app: Application) {
    let warehouse_id = new_warehouse(&app).await;
    let product_id = new_product(&app).await;

    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({ "items": [] }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_bad_request();
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({ "items": [{ "quantity": 2 }] }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": "not-a-uuid", "quantity": 2 }] }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "quantity": 0 }] }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": Uuid::new_v4().to_string(), "quantity": 2 }] }))
        .await
        .assert_not_found();
    app.post(&format!("/api/warehouses/{}/stock/entry", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "quantity": 2 }] }))
        .await
        .assert_not_found();
    app.post("/api/warehouses/not-a-uuid/stock/entry")
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "quantity": 2 }] }))
        .await
        .assert_bad_request();

    let inactive_id = new_warehouse(&app).await;
    deactivate_warehouse(&app, inactive_id).await;
    app.post(&format!("/api/warehouses/{inactive_id}/stock/entry"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "quantity": 2 }] }))
        .await
        .assert_status(422);
}

#[laravel::test]
async fn exit_removes_stock_and_validates_availability(app: Application) {
    let warehouse_id = new_warehouse(&app).await;
    let product_id = new_product(&app).await;
    enter(&app, warehouse_id, product_id, 10).await;

    let response = app
        .post(&format!("/api/warehouses/{warehouse_id}/stock/exit"))
        .token(admin_token())
        .json(json!({
            "items": [{ "productId": product_id.to_string(), "quantity": 4, "notes": "Out" }]
        }))
        .await;
    response
        .assert_created()
        .assert_json_count(1)
        .assert_json_path("0.movementType", "EXIT")
        .assert_json_path("0.previousStock", 10.0)
        .assert_json_path("0.newStock", 6.0)
        .assert_json_path("0.notes", "Out");
    app.assert_database_has(
        "warehouse_stock",
        json!({ "warehouse_id": warehouse_id.to_string(), "product_id": product_id.to_string(), "quantity": 6 }),
    )
    .await;

    app.post(&format!("/api/warehouses/{warehouse_id}/stock/exit"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "quantity": 7 }] }))
        .await
        .assert_status(409);

    let other_product = new_product(&app).await;
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/exit"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": other_product.to_string(), "quantity": 1 }] }))
        .await
        .assert_not_found();

    app.post(&format!("/api/warehouses/{warehouse_id}/stock/exit"))
        .token(admin_token())
        .json(json!({ "items": [] }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/exit"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": Uuid::new_v4().to_string(), "quantity": 1 }] }))
        .await
        .assert_not_found();
    app.post(&format!("/api/warehouses/{}/stock/exit", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "quantity": 1 }] }))
        .await
        .assert_not_found();
    app.post("/api/warehouses/not-a-uuid/stock/exit")
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "quantity": 1 }] }))
        .await
        .assert_bad_request();

    let inactive_id = new_warehouse(&app).await;
    deactivate_warehouse(&app, inactive_id).await;
    app.post(&format!("/api/warehouses/{inactive_id}/stock/exit"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "quantity": 1 }] }))
        .await
        .assert_status(422);
}

#[laravel::test]
async fn adjustment_and_transfer_require_their_own_permissions(app: Application) {
    let source_id = new_warehouse(&app).await;
    let destination_id = new_warehouse(&app).await;
    let product_id = new_product(&app).await;
    enter(&app, source_id, product_id, 10).await;

    let adjustment = json!({
        "items": [{ "productId": product_id.to_string(), "adjustment": -3 }]
    });
    let transfer = json!({
        "destinationWarehouseId": destination_id.to_string(),
        "items": [{ "productId": product_id.to_string(), "quantity": 2 }]
    });

    grant_operator_permission("RECORD_ENTRY").await;
    app.post(&format!("/api/warehouses/{source_id}/stock/adjustment"))
        .token(operator_token())
        .json(adjustment.clone())
        .await
        .assert_forbidden();
    app.post(&format!("/api/warehouses/{source_id}/stock/transfer"))
        .token(operator_token())
        .json(transfer.clone())
        .await
        .assert_forbidden();

    grant_operator_permission("RECORD_ADJUSTMENT").await;
    app.post(&format!("/api/warehouses/{source_id}/stock/adjustment"))
        .token(operator_token())
        .json(adjustment)
        .await
        .assert_created();
    app.post(&format!("/api/warehouses/{source_id}/stock/transfer"))
        .token(operator_token())
        .json(transfer.clone())
        .await
        .assert_forbidden();

    grant_operator_permission("RECORD_TRANSFER").await;
    app.post(&format!("/api/warehouses/{source_id}/stock/transfer"))
        .token(operator_token())
        .json(transfer)
        .await
        .assert_created();
}

#[laravel::test]
async fn adjustment_applies_signed_deltas_and_validates(app: Application) {
    let warehouse_id = new_warehouse(&app).await;
    let product_id = new_product(&app).await;
    enter(&app, warehouse_id, product_id, 10).await;

    let response = app
        .post(&format!("/api/warehouses/{warehouse_id}/stock/adjustment"))
        .token(admin_token())
        .json(json!({
            "items": [{ "productId": product_id.to_string(), "adjustment": -7 }],
            "notes": "Physical count"
        }))
        .await;
    response
        .assert_created()
        .assert_json_count(1)
        .assert_json_path("0.movementType", "ADJUSTMENT")
        .assert_json_path("0.quantity", 7.0)
        .assert_json_path("0.previousStock", 10.0)
        .assert_json_path("0.newStock", 3.0)
        .assert_json_path("0.notes", "Physical count");
    app.assert_database_has(
        "warehouse_stock",
        json!({ "warehouse_id": warehouse_id.to_string(), "product_id": product_id.to_string(), "quantity": 3 }),
    )
    .await;

    let increase = app
        .post(&format!("/api/warehouses/{warehouse_id}/stock/adjustment"))
        .token(admin_token())
        .json(json!({
            "items": [{ "productId": product_id.to_string(), "adjustment": 4 }]
        }))
        .await;
    increase
        .assert_created()
        .assert_json_path("0.movementType", "ADJUSTMENT")
        .assert_json_path("0.quantity", 4.0)
        .assert_json_path("0.previousStock", 3.0)
        .assert_json_path("0.newStock", 7.0);

    let second_product = new_product(&app).await;
    enter(&app, warehouse_id, second_product, 5).await;
    let batch = app
        .post(&format!("/api/warehouses/{warehouse_id}/stock/adjustment"))
        .token(admin_token())
        .json(json!({
            "items": [
                { "productId": product_id.to_string(), "adjustment": 1 },
                { "productId": second_product.to_string(), "adjustment": -2 }
            ]
        }))
        .await;
    batch
        .assert_created()
        .assert_json_count(2)
        .assert_json_path("0.newStock", 8.0)
        .assert_json_path("1.newStock", 3.0);
    app.assert_database_has(
        "warehouse_stock",
        json!({ "warehouse_id": warehouse_id.to_string(), "product_id": second_product.to_string(), "quantity": 3 }),
    )
    .await;

    app.post(&format!("/api/warehouses/{warehouse_id}/stock/adjustment"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "adjustment": 0 }] }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/adjustment"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "adjustment": -99 }] }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/adjustment"))
        .token(admin_token())
        .json(json!({ "items": [] }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/adjustment"))
        .token(admin_token())
        .json(json!({ "items": [{ "adjustment": 1 }] }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/adjustment"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": "not-a-uuid", "adjustment": 1 }] }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/adjustment"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": Uuid::new_v4().to_string(), "adjustment": 1 }] }))
        .await
        .assert_not_found();
    app.post(&format!("/api/warehouses/{}/stock/adjustment", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "adjustment": 1 }] }))
        .await
        .assert_not_found();
    app.post("/api/warehouses/not-a-uuid/stock/adjustment")
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "adjustment": 1 }] }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn transfer_moves_stock_between_warehouses_and_validates(app: Application) {
    let source_id = new_warehouse(&app).await;
    let destination_id = new_warehouse(&app).await;
    let product_id = new_product(&app).await;
    enter(&app, source_id, product_id, 10).await;

    let response = app
        .post(&format!("/api/warehouses/{source_id}/stock/transfer"))
        .token(admin_token())
        .json(json!({
            "destinationWarehouseId": destination_id.to_string(),
            "items": [{ "productId": product_id.to_string(), "quantity": 4 }],
            "notes": "Transfer"
        }))
        .await;
    response
        .assert_created()
        .assert_json_count(2)
        .assert_json_path("0.movementType", "TRANSFER_OUT")
        .assert_json_path("0.newStock", 6.0)
        .assert_json_path("1.movementType", "TRANSFER_IN")
        .assert_json_path("1.newStock", 4.0)
        .assert_json_path("1.referenceType", "TRANSFER");
    let out_id = response.json()[0]["id"].as_str().expect("out id").to_owned();
    assert_eq!(response.json()[1]["originMovementId"], out_id);
    assert_eq!(
        response.json()[0]["transferBatchId"],
        response.json()[1]["transferBatchId"]
    );

    app.assert_database_has(
        "warehouse_stock",
        json!({ "warehouse_id": source_id.to_string(), "product_id": product_id.to_string(), "quantity": 6 }),
    )
    .await;
    app.assert_database_has(
        "warehouse_stock",
        json!({ "warehouse_id": destination_id.to_string(), "product_id": product_id.to_string(), "quantity": 4 }),
    )
    .await;

    app.post(&format!("/api/warehouses/{source_id}/stock/transfer"))
        .token(admin_token())
        .json(json!({
            "destinationWarehouseId": destination_id.to_string(),
            "items": [{ "productId": product_id.to_string(), "quantity": 7 }]
        }))
        .await
        .assert_status(409);

    let other_product = new_product(&app).await;
    app.post(&format!("/api/warehouses/{source_id}/stock/transfer"))
        .token(admin_token())
        .json(json!({
            "destinationWarehouseId": destination_id.to_string(),
            "items": [{ "productId": other_product.to_string(), "quantity": 1 }]
        }))
        .await
        .assert_not_found();

    app.post(&format!("/api/warehouses/{source_id}/stock/transfer"))
        .token(admin_token())
        .json(json!({
            "items": [{ "productId": product_id.to_string(), "quantity": 1 }]
        }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/warehouses/{source_id}/stock/transfer"))
        .token(admin_token())
        .json(json!({
            "destinationWarehouseId": Uuid::new_v4().to_string(),
            "items": [{ "productId": product_id.to_string(), "quantity": 1 }]
        }))
        .await
        .assert_not_found();
    app.post(&format!("/api/warehouses/{source_id}/stock/transfer"))
        .token(admin_token())
        .json(json!({
            "destinationWarehouseId": "not-a-uuid",
            "items": [{ "productId": product_id.to_string(), "quantity": 1 }]
        }))
        .await
        .assert_bad_request();

    let inactive_id = new_warehouse(&app).await;
    deactivate_warehouse(&app, inactive_id).await;
    app.post(&format!("/api/warehouses/{source_id}/stock/transfer"))
        .token(admin_token())
        .json(json!({
            "destinationWarehouseId": inactive_id.to_string(),
            "items": [{ "productId": product_id.to_string(), "quantity": 1 }]
        }))
        .await
        .assert_status(422);

    // Same-warehouse transfer keeps the stock unchanged.
    let response = app
        .post(&format!("/api/warehouses/{source_id}/stock/transfer"))
        .token(admin_token())
        .json(json!({
            "destinationWarehouseId": source_id.to_string(),
            "items": [{ "productId": product_id.to_string(), "quantity": 2 }]
        }))
        .await;
    response.assert_created().assert_json_count(2);
    app.assert_database_has(
        "warehouse_stock",
        json!({ "warehouse_id": source_id.to_string(), "product_id": product_id.to_string(), "quantity": 6 }),
    )
    .await;

    app.post("/api/warehouses/not-a-uuid/stock/transfer")
        .token(admin_token())
        .json(json!({
            "destinationWarehouseId": destination_id.to_string(),
            "items": [{ "productId": product_id.to_string(), "quantity": 1 }]
        }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn transfer_moves_multiple_products_in_one_request(app: Application) {
    let source_id = new_warehouse(&app).await;
    let destination_id = new_warehouse(&app).await;
    let first_id = new_product(&app).await;
    let second_id = new_product(&app).await;
    enter(&app, source_id, first_id, 10).await;
    enter(&app, source_id, second_id, 5).await;

    app.post(&format!("/api/warehouses/{source_id}/stock/transfer"))
        .token(admin_token())
        .json(json!({
            "destinationWarehouseId": destination_id.to_string(),
            "items": [
                { "productId": first_id.to_string(), "quantity": 4 },
                { "productId": second_id.to_string(), "quantity": 2 }
            ],
            "notes": "Batch"
        }))
        .await
        .assert_created()
        .assert_json_count(4)
        .assert_json_path("0.movementType", "TRANSFER_OUT")
        .assert_json_path("1.movementType", "TRANSFER_IN")
        .assert_json_path("2.movementType", "TRANSFER_OUT")
        .assert_json_path("3.movementType", "TRANSFER_IN");

    app.assert_database_has(
        "warehouse_stock",
        json!({ "warehouse_id": source_id.to_string(), "product_id": first_id.to_string(), "quantity": 6 }),
    )
    .await;
    app.assert_database_has(
        "warehouse_stock",
        json!({ "warehouse_id": destination_id.to_string(), "product_id": first_id.to_string(), "quantity": 4 }),
    )
    .await;
    app.assert_database_has(
        "warehouse_stock",
        json!({ "warehouse_id": source_id.to_string(), "product_id": second_id.to_string(), "quantity": 3 }),
    )
    .await;
    app.assert_database_has(
        "warehouse_stock",
        json!({ "warehouse_id": destination_id.to_string(), "product_id": second_id.to_string(), "quantity": 2 }),
    )
    .await;

    app.post(&format!("/api/warehouses/{source_id}/stock/transfer"))
        .token(admin_token())
        .json(json!({
            "destinationWarehouseId": destination_id.to_string(),
            "items": [{ "productId": first_id.to_string(), "quantity": 1 }]
        }))
        .await
        .assert_created();
}
