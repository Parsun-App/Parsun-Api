use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_token, operator_token};
use crate::support::fixtures::unique_name;
use crate::treasury::infrastructure::web::{
    add_stock, create_customer, create_invoice, create_payment, create_payment_method, create_product,
    create_warehouse, ensure_payment_method_base,
};

#[laravel::test]
async fn requires_authentication_for_payment_method_endpoints(app: Application) {
    app.get("/api/payment-methods").await.assert_unauthorized();
    app.post("/api/payment-methods")
        .json(json!({ "name": "Cash" }))
        .await
        .assert_unauthorized();
    let id = Uuid::new_v4();
    app.get(&format!("/api/payment-methods/{id}"))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/payment-methods/{id}"))
        .json(json!({ "name": "x" }))
        .await
        .assert_unauthorized();
    app.patch(&format!("/api/payment-methods/{id}/toggle"))
        .await
        .assert_unauthorized();
    app.delete(&format!("/api/payment-methods/{id}"))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn creates_payment_method_and_persists_it(app: Application) {
    ensure_payment_method_base().await;
    let name = unique_name("Cash");
    let response = app
        .post("/api/payment-methods")
        .token(admin_token())
        .json(json!({ "name": name, "description": "Counter cash" }))
        .await;
    response.assert_created().assert_json_path("name", name.clone());
    assert!(response.json()["code"].as_str().unwrap().starts_with("PM-"));
    let id = response.json()["id"].as_str().unwrap().to_owned();
    app.assert_database_has("payment_methods", json!({ "id": id, "name": name, "is_active": true }))
        .await;
}

#[laravel::test]
async fn rejects_blank_payment_method_name(app: Application) {
    app.post("/api/payment-methods")
        .token(admin_token())
        .json(json!({ "name": "   " }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn operator_can_list_search_and_filter_payment_methods(app: Application) {
    let prefix = unique_name("FilterPM").replace(' ', "-");
    let active_id = create_payment_method(&app, &format!("{prefix}-Active")).await;
    let inactive_id = create_payment_method(&app, &format!("{prefix}-Inactive")).await;
    app.patch(&format!("/api/payment-methods/{inactive_id}/toggle"))
        .token(admin_token())
        .await
        .assert_ok();

    app.get(&format!("/api/payment-methods?search={prefix}&active=true"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", active_id.to_string());
}

#[laravel::test]
async fn gets_updates_toggles_and_looks_up_missing_payment_method(app: Application) {
    let id = create_payment_method(&app, &unique_name("LookupPM")).await;

    app.get(&format!("/api/payment-methods/{id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("id", id.to_string());

    let updated_name = unique_name("UpdatedPM");
    app.put(&format!("/api/payment-methods/{id}"))
        .token(admin_token())
        .json(json!({ "name": updated_name, "description": "Updated", "isActive": false }))
        .await
        .assert_ok()
        .assert_json_path("name", updated_name)
        .assert_json_path("isActive", false);

    app.patch(&format!("/api/payment-methods/{id}/toggle"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("isActive", true);

    app.put(&format!("/api/payment-methods/{id}"))
        .token(admin_token())
        .json(json!({ "name": " " }))
        .await
        .assert_bad_request();

    let missing = Uuid::new_v4();
    app.get(&format!("/api/payment-methods/{missing}"))
        .token(admin_token())
        .await
        .assert_not_found();
    app.put(&format!("/api/payment-methods/{missing}"))
        .token(admin_token())
        .json(json!({ "name": "Nope" }))
        .await
        .assert_not_found();
    app.patch(&format!("/api/payment-methods/{missing}/toggle"))
        .token(admin_token())
        .await
        .assert_not_found();
    app.delete(&format!("/api/payment-methods/{missing}"))
        .token(admin_token())
        .await
        .assert_not_found();

    app.get("/api/payment-methods/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn deletes_unused_payment_method_and_blocks_method_with_payments(app: Application) {
    let id = create_payment_method(&app, &unique_name("DeletePM")).await;
    app.delete(&format!("/api/payment-methods/{id}"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.get(&format!("/api/payment-methods/{id}"))
        .token(admin_token())
        .await
        .assert_not_found();

    let used = create_payment_method(&app, &unique_name("UsedPM")).await;
    let warehouse = create_warehouse(&app, "PM").await;
    let product = create_product(&app, "PMProduct").await;
    add_stock(&app, warehouse, product, 5.0).await;
    let (customer, _) = create_customer(&app, "PMCustomer", false, warehouse).await;
    let invoice = create_invoice(&app, customer, product, warehouse, 1.0, 100.0).await;
    create_payment(&app, customer, invoice, Some(used), 25.0, "PENDING").await;

    app.delete(&format!("/api/payment-methods/{used}"))
        .token(admin_token())
        .await
        .assert_status(409);
}
