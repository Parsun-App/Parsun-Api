use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_token;
use crate::support::fixtures::{create_category, unique_name};

#[laravel::test]
async fn requires_authentication_to_list_categories(app: Application) {
    app.get("/api/categories").await.assert_unauthorized();
}

#[laravel::test]
async fn creates_category_and_persists_it(app: Application) {
    let name = unique_name("Category");

    let response = app
        .post("/api/categories")
        .token(admin_token())
        .json(json!({ "name": name, "description": "Storefront items" }))
        .await;

    response.assert_created().assert_json(json!({
        "name": name,
        "description": "Storefront items",
        "active": true,
        "productCount": 0
    }));
    let id = response.json()["id"].as_str().expect("category id").to_owned();
    app.assert_database_has("categories", json!({ "id": id, "name": name, "active": true }))
        .await;
}

#[laravel::test]
async fn rejects_duplicate_category_name(app: Application) {
    let name = unique_name("Duplicate");
    create_category(&app, &name).await;

    app.post("/api/categories")
        .token(admin_token())
        .json(json!({ "name": name }))
        .await
        .assert_status(409);
}

#[laravel::test]
async fn rejects_blank_category_name(app: Application) {
    app.post("/api/categories")
        .token(admin_token())
        .json(json!({ "name": "   " }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn lists_categories_filtered_by_search(app: Application) {
    let prefix = unique_name("Filter").replace(' ', "-");
    create_category(&app, &format!("{prefix}-One")).await;
    create_category(&app, &format!("{prefix}-Two")).await;

    app.get(&format!("/api/categories?search={prefix}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 2)
        .assert_json_count_at("content", 2);
}

#[laravel::test]
async fn gets_category_by_id(app: Application) {
    let name = unique_name("Lookup");
    let id = create_category(&app, &name).await;

    app.get(&format!("/api/categories/{id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({ "id": id.to_string(), "name": name, "active": true }));
}

#[laravel::test]
async fn returns_not_found_for_missing_category(app: Application) {
    let id = Uuid::new_v4();

    app.get(&format!("/api/categories/{id}"))
        .token(admin_token())
        .await
        .assert_not_found();
}

#[laravel::test]
async fn returns_bad_request_for_invalid_category_id(app: Application) {
    app.get("/api/categories/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn updates_category_and_persists_changes(app: Application) {
    let name = unique_name("Update");
    let updated_name = unique_name("Updated");
    let id = create_category(&app, &name).await;

    app.put(&format!("/api/categories/{id}"))
        .token(admin_token())
        .json(json!({ "name": updated_name, "description": "Updated", "active": false }))
        .await
        .assert_ok()
        .assert_json(json!({ "id": id.to_string(), "name": updated_name, "active": false }));

    app.assert_database_has(
        "categories",
        json!({ "id": id.to_string(), "name": updated_name, "active": false }),
    )
    .await;
}

#[laravel::test]
async fn deletes_category_by_deactivating_it(app: Application) {
    let name = unique_name("Delete");
    let id = create_category(&app, &name).await;

    app.delete(&format!("/api/categories/{id}"))
        .token(admin_token())
        .await
        .assert_no_content();

    app.assert_database_has("categories", json!({ "id": id.to_string(), "active": false }))
        .await;
}
