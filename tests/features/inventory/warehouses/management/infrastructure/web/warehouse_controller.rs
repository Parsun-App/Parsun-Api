use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_token, operator_token};
use crate::support::fixtures::create_category;
use crate::support::fixtures::unique_name;
use crate::warehouses::{create_product_fixture, create_warehouse_fixture};

#[laravel::test]
async fn warehouse_endpoints_require_authentication(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/warehouses").await.assert_unauthorized();
    app.post("/api/warehouses")
        .json(json!({ "code": "WH", "name": "Name" }))
        .await
        .assert_unauthorized();
    app.get("/api/warehouses/options").await.assert_unauthorized();
    app.get(&format!("/api/warehouses/{id}")).await.assert_unauthorized();
    app.put(&format!("/api/warehouses/{id}"))
        .json(json!({ "name": "Name" }))
        .await
        .assert_unauthorized();
    app.delete(&format!("/api/warehouses/{id}")).await.assert_unauthorized();
}

#[laravel::test]
async fn operator_token_is_forbidden_from_listing_warehouses(app: Application) {
    app.get("/api/warehouses").token(operator_token()).await.assert_forbidden();
}

#[laravel::test]
async fn creates_warehouse_and_persists_it(app: Application) {
    let code = unique_name("WhCreate").replace(' ', "-");
    let name = unique_name("Warehouse Create");

    let response = app
        .post("/api/warehouses")
        .token(admin_token())
        .json(json!({
            "code": format!("  {code}  "),
            "name": name,
            "address": "Calle 1",
            "state": "Distrito Capital",
            "municipality": "Caracas",
            "postalCode": "1010"
        }))
        .await;

    response.assert_created().assert_json(json!({
        "code": code.to_uppercase(),
        "name": name,
        "address": "Calle 1",
        "state": "Distrito Capital",
        "municipality": "Caracas",
        "postalCode": "1010",
        "active": true,
        "deletable": true
    }));
    let id = response.json()["id"].as_str().expect("id").to_owned();
    app.assert_database_has(
        "warehouses",
        json!({
            "id": id,
            "code": code.to_uppercase(),
            "name": name,
            "active": true
        }),
    )
    .await;
}

#[laravel::test]
async fn rejects_duplicate_code_and_invalid_creation(app: Application) {
    let code = unique_name("WhDup").replace(' ', "-");
    create_warehouse_fixture(&app, &code, "Original Warehouse").await;

    app.post("/api/warehouses")
        .token(admin_token())
        .json(json!({
            "code": code.to_lowercase(),
            "name": "Duplicate",
            "address": "Calle 1"
        }))
        .await
        .assert_status(409);

    app.post("/api/warehouses")
        .token(admin_token())
        .json(json!({ "code": "   ", "name": "Blank Code", "address": "Calle 1" }))
        .await
        .assert_bad_request();

    app.post("/api/warehouses")
        .token(admin_token())
        .json(json!({ "code": unique_name("BlankName").replace(' ', "-"), "name": "   ", "address": "Calle 1" }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn lists_warehouses_with_filters_and_pagination(app: Application) {
    let prefix = unique_name("WhList").replace(' ', "-");
    let first_id = create_warehouse_fixture(&app, &format!("{prefix}-A"), &format!("{prefix} Alpha")).await;
    create_warehouse_fixture(&app, &format!("{prefix}-B"), &format!("{prefix} Beta")).await;

    let response = app
        .get(&format!(
            "/api/warehouses?search={prefix}&page=0&size=1&orderBy=name&orderDir=asc"
        ))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_json_path("totalElements", 2)
        .assert_json_path("totalPages", 2)
        .assert_json_path("size", 1)
        .assert_json_count_at("content", 1)
        .assert_json_path("content.0.id", first_id.to_string())
        .assert_json_path("content.0.active", true);

    let response = app
        .get(&format!("/api/warehouses?search={prefix}&orderBy=code&orderDir=desc"))
        .token(admin_token())
        .await;
    response.assert_ok().assert_json_path("totalElements", 2);
    assert!(
        response.json()["content"][0]["code"]
            .as_str()
            .expect("code")
            .ends_with("-B")
    );
}

#[laravel::test]
async fn delete_action_excludes_warehouses_with_associated_records(app: Application) {
    let prefix = unique_name("WhAction").replace(' ', "-");
    let stocked_id = create_warehouse_fixture(&app, &format!("{prefix}-A"), &format!("{prefix} Stocked")).await;
    let empty_id = create_warehouse_fixture(&app, &format!("{prefix}-B"), &format!("{prefix} Empty")).await;
    let category_id = create_category(&app, &unique_name("WhAction Cat")).await;
    let product_id = create_product_fixture(
        &app,
        category_id,
        &unique_name("WhActionSku").replace(' ', "-"),
        &unique_name("WhAction Product"),
    )
    .await;
    app.post(&format!("/api/warehouses/{stocked_id}/stock/entry"))
        .token(admin_token())
        .json(json!({
            "items": [{ "productId": product_id.to_string(), "quantity": 2 }]
        }))
        .await
        .assert_created();

    let response = app
        .get(&format!("/api/warehouses?search={prefix}&action=DELETE"))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_count_at("content", 1)
        .assert_json_path("content.0.id", empty_id.to_string());
}

#[laravel::test]
async fn lists_warehouse_options_filtered_by_active(app: Application) {
    let prefix = unique_name("WhOpt").replace(' ', "-");
    let active_id = create_warehouse_fixture(&app, &format!("{prefix}-A"), &format!("{prefix} Active")).await;
    let inactive_id = create_warehouse_fixture(&app, &format!("{prefix}-B"), &format!("{prefix} Inactive")).await;
    app.put(&format!("/api/warehouses/{inactive_id}"))
        .token(admin_token())
        .json(json!({
            "name": format!("{prefix} Inactive"),
            "address": "Calle 1",
            "active": false
        }))
        .await
        .assert_ok();

    let active = app
        .get("/api/warehouses/options?active=true")
        .token(admin_token())
        .await;
    active.assert_ok();
    let active_list = active.json();
    let active_array = active_list.as_array().expect("array");
    assert!(active_array.iter().any(|item| item["id"] == active_id.to_string()));
    assert!(!active_array.iter().any(|item| item["id"] == inactive_id.to_string()));

    let all = app.get("/api/warehouses/options").token(admin_token()).await;
    all.assert_ok();
    let all_json = all.json();
    let all_array = all_json.as_array().expect("array");
    assert!(all_array.iter().any(|item| item["id"] == active_id.to_string()));
    assert!(all_array.iter().any(|item| item["id"] == inactive_id.to_string()));
}

#[laravel::test]
async fn gets_warehouse_by_id_and_handles_missing_or_invalid_id(app: Application) {
    let code = unique_name("WhGet").replace(' ', "-");
    let name = unique_name("Warehouse Get");
    let id = create_warehouse_fixture(&app, &code, &name).await;

    app.get(&format!("/api/warehouses/{id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("id", id.to_string())
        .assert_json_path("code", code.to_uppercase())
        .assert_json_path("name", name)
        .assert_json_path("deletable", true);

    app.get(&format!("/api/warehouses/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get("/api/warehouses/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn updates_warehouse_and_persists_changes(app: Application) {
    let id = create_warehouse_fixture(
        &app,
        &unique_name("WhUpd").replace(' ', "-"),
        &unique_name("Before Update"),
    )
    .await;
    let updated_name = unique_name("After Update");

    app.put(&format!("/api/warehouses/{id}"))
        .token(admin_token())
        .json(json!({
            "name": updated_name,
            "address": "Calle 2",
            "state": "Miranda",
            "municipality": "Petare",
            "postalCode": "1070",
            "active": false
        }))
        .await
        .assert_ok()
        .assert_json_path("id", id.to_string())
        .assert_json_path("name", updated_name.clone())
        .assert_json_path("address", "Calle 2")
        .assert_json_path("active", false);

    app.assert_database_has(
        "warehouses",
        json!({
            "id": id.to_string(),
            "name": updated_name,
            "address": "Calle 2",
            "active": false
        }),
    )
    .await;

    app.put(&format!("/api/warehouses/{id}"))
        .token(admin_token())
        .json(json!({ "name": "   ", "address": "Calle 2" }))
        .await
        .assert_bad_request();

    app.put(&format!("/api/warehouses/{}", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "name": "Missing", "address": "Calle 1" }))
        .await
        .assert_not_found();

    app.put("/api/warehouses/not-a-uuid")
        .token(admin_token())
        .json(json!({ "name": "Invalid", "address": "Calle 1" }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn deletes_warehouse_by_deactivating_and_rejects_associated(app: Application) {
    let id = create_warehouse_fixture(
        &app,
        &unique_name("WhDel").replace(' ', "-"),
        &unique_name("Warehouse Delete"),
    )
    .await;

    app.delete(&format!("/api/warehouses/{id}"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.assert_database_has("warehouses", json!({ "id": id.to_string(), "active": false }))
        .await;

    let associated_id = create_warehouse_fixture(
        &app,
        &unique_name("WhDelAssoc").replace(' ', "-"),
        &unique_name("Warehouse Associated"),
    )
    .await;
    let category_id = create_category(&app, &unique_name("WhDel Cat")).await;
    let product_id = create_product_fixture(
        &app,
        category_id,
        &unique_name("WhDelSku").replace(' ', "-"),
        &unique_name("WhDel Product"),
    )
    .await;
    app.post(&format!("/api/warehouses/{associated_id}/stock/entry"))
        .token(admin_token())
        .json(json!({
            "items": [{ "productId": product_id.to_string(), "quantity": 1 }]
        }))
        .await
        .assert_created();

    app.delete(&format!("/api/warehouses/{associated_id}"))
        .token(admin_token())
        .await
        .assert_status(409);
    app.assert_database_has("warehouses", json!({ "id": associated_id.to_string(), "active": true }))
        .await;

    app.delete(&format!("/api/warehouses/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.delete("/api/warehouses/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
}
