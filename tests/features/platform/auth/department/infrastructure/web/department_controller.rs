use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_token, operator_token};
use crate::support::fixtures::unique_name;

async fn create_department(app: &Application, name: &str) -> (String, serde_json::Value) {
    let response = app
        .post("/api/departments")
        .token(admin_token())
        .json(json!({ "name": name, "description": "Test department" }))
        .await;
    response.assert_created();
    let body = response.json();
    let id = body["id"].as_str().expect("department id").to_owned();
    (id, body)
}

#[laravel::test]
async fn requires_authentication_to_list_departments(app: Application) {
    app.get("/api/departments").await.assert_unauthorized();
    app.get("/api/departments/options").await.assert_unauthorized();
    app.post("/api/departments")
        .json(json!({ "name": "No token" }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn admin_lists_departments_with_seeded_rows(app: Application) {
    app.get("/api/departments")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_count(2)
        .assert_json_path("0.name", "Administration")
        .assert_json_path("1.name", "Sales");
}

#[laravel::test]
async fn operator_cannot_list_or_create_departments(app: Application) {
    app.get("/api/departments")
        .token(operator_token())
        .await
        .assert_forbidden();
    app.post("/api/departments")
        .token(operator_token())
        .json(json!({ "name": "Forbidden" }))
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn list_delete_action_filters_referenced_departments(app: Application) {
    let name = unique_name("Delete Candidate");
    let (id, _) = create_department(&app, &name).await;

    let response = app.get("/api/departments?action=DELETE").token(admin_token()).await;
    response.assert_ok();
    let items = response.json();
    let ids: Vec<&str> = items
        .as_array()
        .expect("array")
        .iter()
        .filter_map(|item| item["id"].as_str())
        .collect();
    assert!(ids.contains(&id.as_str()));
    assert!(!ids.contains(&"039202ac-5005-397d-9d7f-3738bf175d13"));
}

#[laravel::test]
async fn options_returns_only_active_departments_for_admin(app: Application) {
    let inactive_name = unique_name("Inactive Dept");
    let (inactive_id, _) = create_department(&app, &inactive_name).await;
    app.put(&format!("/api/departments/{inactive_id}"))
        .token(admin_token())
        .json(json!({
            "name": inactive_name,
            "active": false,
            "version": 0
        }))
        .await
        .assert_ok();

    let response = app.get("/api/departments/options").token(admin_token()).await;
    response.assert_ok();
    let options = response.json();
    let names: Vec<&str> = options
        .as_array()
        .expect("array")
        .iter()
        .filter_map(|item| item["name"].as_str())
        .collect();
    assert!(names.contains(&"Administration"));
    assert!(names.contains(&"Sales"));
    assert!(!names.contains(&inactive_name.as_str()));

    app.get("/api/departments/options")
        .token(operator_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn creates_department_and_persists_it(app: Application) {
    let name = unique_name("Support");
    let response = app
        .post("/api/departments")
        .token(admin_token())
        .json(json!({ "name": format!("  {name}  "), "description": " Help desk " }))
        .await;

    response.assert_created().assert_json(json!({
        "name": name,
        "description": "Help desk",
        "active": true,
        "version": 0
    }));
    let id = response.json()["id"].as_str().expect("id").to_owned();
    app.assert_database_has(
        "auth_departments",
        json!({ "id": id, "name": name, "description": "Help desk", "active": true, "version": 0 }),
    )
    .await;
}

#[laravel::test]
async fn create_rejects_duplicate_blank_and_long_names(app: Application) {
    let name = unique_name("Duplicate Dept");
    create_department(&app, &name).await;

    app.post("/api/departments")
        .token(admin_token())
        .json(json!({ "name": name.to_uppercase() }))
        .await
        .assert_conflict();

    app.post("/api/departments")
        .token(admin_token())
        .json(json!({ "name": "   " }))
        .await
        .assert_bad_request();

    app.post("/api/departments")
        .token(admin_token())
        .json(json!({ "name": "x".repeat(101) }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn find_returns_department_or_error_cases(app: Application) {
    app.get("/api/departments/039202ac-5005-397d-9d7f-3738bf175d13")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({
            "id": "039202ac-5005-397d-9d7f-3738bf175d13",
            "name": "Administration",
            "description": "Back office",
            "active": true,
            "version": 0
        }));

    app.get(&format!("/api/departments/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();

    app.get("/api/departments/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();

    app.get("/api/departments/039202ac-5005-397d-9d7f-3738bf175d13")
        .token(operator_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn updates_department_with_version_and_detects_conflicts(app: Application) {
    let name = unique_name("Update Dept");
    let updated_name = unique_name("Updated Dept");
    let (id, _) = create_department(&app, &name).await;

    let response = app
        .put(&format!("/api/departments/{id}"))
        .token(admin_token())
        .json(json!({
            "name": updated_name,
            "description": "Updated",
            "active": true,
            "version": 0
        }))
        .await;
    response
        .assert_ok()
        .assert_json_path("name", &updated_name)
        .assert_json_path("version", 1);

    app.assert_database_has(
        "auth_departments",
        json!({ "id": id, "name": updated_name, "description": "Updated", "version": 1 }),
    )
    .await;

    app.put(&format!("/api/departments/{id}"))
        .token(admin_token())
        .json(json!({ "name": updated_name, "active": true }))
        .await
        .assert_bad_request();

    app.put(&format!("/api/departments/{id}"))
        .token(admin_token())
        .json(json!({ "name": updated_name, "active": true, "version": 0 }))
        .await
        .assert_conflict();

    app.put(&format!("/api/departments/{}", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "name": "Missing", "version": 0 }))
        .await
        .assert_not_found();

    app.put(&format!("/api/departments/{id}"))
        .token(operator_token())
        .json(json!({ "name": updated_name, "version": 1 }))
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn update_rejects_duplicate_name_and_deactivating_referenced_department(app: Application) {
    let name = unique_name("Another Dept");
    let (other_id, _) = create_department(&app, &name).await;

    app.put("/api/departments/039202ac-5005-397d-9d7f-3738bf175d13")
        .token(admin_token())
        .json(json!({ "name": name, "active": true, "version": 0 }))
        .await
        .assert_conflict();

    app.put("/api/departments/039202ac-5005-397d-9d7f-3738bf175d13")
        .token(admin_token())
        .json(json!({ "name": "Administration", "active": false, "version": 0 }))
        .await
        .assert_conflict();

    let _ = other_id;
}

#[laravel::test]
async fn deletes_unreferenced_department_and_rejects_referenced_or_missing(app: Application) {
    let name = unique_name("Delete Dept");
    let (id, _) = create_department(&app, &name).await;

    app.delete(&format!("/api/departments/{id}"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.assert_database_missing("auth_departments", json!({ "id": id }))
        .await;

    app.delete("/api/departments/039202ac-5005-397d-9d7f-3738bf175d13")
        .token(admin_token())
        .await
        .assert_conflict();

    app.delete(&format!("/api/departments/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();

    app.delete("/api/departments/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();

    app.delete(&format!("/api/departments/{id}"))
        .token(operator_token())
        .await
        .assert_forbidden();
}
