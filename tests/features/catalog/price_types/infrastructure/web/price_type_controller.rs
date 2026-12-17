use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_token;
use crate::support::fixtures::{create_price_type, unique_name};

#[laravel::test]
async fn requires_authentication_to_list_price_types(app: Application) {
    app.get("/api/price-types").await.assert_unauthorized();
}

#[laravel::test]
async fn creates_price_type_and_persists_it(app: Application) {
    let name = unique_name("Price Type");

    let response = app
        .post("/api/price-types")
        .token(admin_token())
        .json(json!({ "name": name, "description": "Storefront prices" }))
        .await;

    response.assert_created().assert_json(json!({
        "name": name,
        "description": "Storefront prices",
        "active": true
    }));
    let id = response.json()["id"].as_str().expect("price type id").to_owned();
    app.assert_database_has("price_types", json!({ "id": id, "name": name, "active": true }))
        .await;
}

#[laravel::test]
async fn rejects_duplicate_price_type_name(app: Application) {
    let name = unique_name("Duplicate Price Type");
    create_price_type(&app, &name).await;

    app.post("/api/price-types")
        .token(admin_token())
        .json(json!({ "name": name }))
        .await
        .assert_status(409);
}

#[laravel::test]
async fn rejects_blank_price_type_name(app: Application) {
    app.post("/api/price-types")
        .token(admin_token())
        .json(json!({ "name": "   " }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn lists_price_types_filtered_by_search(app: Application) {
    let prefix = unique_name("FilterPriceType").replace(' ', "-");
    create_price_type(&app, &format!("{prefix}-One")).await;
    create_price_type(&app, &format!("{prefix}-Two")).await;

    app.get(&format!("/api/price-types?search={prefix}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 2)
        .assert_json_count_at("content", 2);
}

#[laravel::test]
async fn gets_price_type_by_id(app: Application) {
    let name = unique_name("Lookup Price Type");
    let id = create_price_type(&app, &name).await;

    app.get(&format!("/api/price-types/{id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({ "id": id.to_string(), "name": name, "active": true }));
}

#[laravel::test]
async fn returns_not_found_for_missing_price_type(app: Application) {
    let id = Uuid::new_v4();

    app.get(&format!("/api/price-types/{id}"))
        .token(admin_token())
        .await
        .assert_not_found();
}

#[laravel::test]
async fn returns_bad_request_for_invalid_price_type_id(app: Application) {
    app.get("/api/price-types/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn updates_price_type_and_persists_changes(app: Application) {
    let name = unique_name("Update Price Type");
    let updated_name = unique_name("Updated Price Type");
    let id = create_price_type(&app, &name).await;

    app.put(&format!("/api/price-types/{id}"))
        .token(admin_token())
        .json(json!({ "name": updated_name, "description": "Updated", "active": false }))
        .await
        .assert_ok()
        .assert_json(json!({ "id": id.to_string(), "name": updated_name, "active": false }));

    app.assert_database_has(
        "price_types",
        json!({ "id": id.to_string(), "name": updated_name, "active": false }),
    )
    .await;
}

#[laravel::test]
async fn deletes_price_type(app: Application) {
    let name = unique_name("Delete Price Type");
    let id = create_price_type(&app, &name).await;

    app.delete(&format!("/api/price-types/{id}"))
        .token(admin_token())
        .await
        .assert_no_content();

    app.assert_database_missing("price_types", json!({ "id": id.to_string() }))
        .await;
}
