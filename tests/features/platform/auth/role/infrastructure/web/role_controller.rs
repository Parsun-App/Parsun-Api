use app::features::platform::auth::authorization::domain::services::permission_catalog::all_permissions;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_token, operator_token};
use crate::support::fixtures::unique_name;

async fn create_role(app: &Application, name: &str, permissions: Vec<&str>) -> (String, serde_json::Value) {
    let response = app
        .post("/api/roles")
        .token(admin_token())
        .json(json!({
            "name": name,
            "description": "Test role",
            "permissions": permissions
        }))
        .await;
    response.assert_created();
    let body = response.json();
    let id = body["id"].as_str().expect("role id").to_owned();
    (id, body)
}

#[laravel::test]
async fn requires_authentication_to_list_roles(app: Application) {
    app.get("/api/roles").await.assert_unauthorized();
    app.get("/api/roles/options").await.assert_unauthorized();
    app.post("/api/roles")
        .json(json!({ "name": "No token" }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn admin_lists_roles_with_system_permissions_and_operator_is_forbidden(app: Application) {
    let response = app.get("/api/roles").token(admin_token()).await;
    response.assert_ok();
    let roles = response.json();
    let role_names: Vec<&str> = roles
        .as_array()
        .expect("array")
        .iter()
        .filter_map(|role| role["name"].as_str())
        .collect();
    assert!(role_names.contains(&"System administrator"));
    assert!(role_names.contains(&"Operator"));

    let system = roles
        .as_array()
        .expect("array")
        .iter()
        .find(|role| role["systemKey"] == "SYSTEM_ADMIN")
        .expect("system role");
    assert_eq!(
        system["permissions"].as_array().expect("permissions").len(),
        all_permissions().len()
    );

    app.get("/api/roles").token(operator_token()).await.assert_forbidden();
}

#[laravel::test]
async fn list_edit_action_excludes_system_role(app: Application) {
    let response = app.get("/api/roles?action=EDIT").token(admin_token()).await;
    response.assert_ok();
    let roles = response.json();
    let roles = roles.as_array().expect("array");
    assert!(roles.iter().any(|role| role["name"] == "Operator"));
    assert!(roles.iter().all(|role| role["systemKey"] != "SYSTEM_ADMIN"));

    app.get("/api/roles?action=EDIT")
        .token(operator_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn list_delete_action_excludes_system_and_referenced_roles(app: Application) {
    let name = unique_name("Deletable Role");
    let (id, _) = create_role(&app, &name, vec![]).await;

    let response = app.get("/api/roles?action=DELETE").token(admin_token()).await;
    response.assert_ok();
    let roles = response.json();
    let ids: Vec<&str> = roles
        .as_array()
        .expect("array")
        .iter()
        .filter_map(|role| role["id"].as_str())
        .collect();
    assert!(ids.contains(&id.as_str()));
    assert!(!ids.contains(&"d74ac67a-3929-3101-b622-e5d901ee1d6e"));
    assert!(!ids.contains(&"19d7455a-2972-3fa1-9e65-bb41a3c313af"));

    app.get("/api/roles?action=DELETE")
        .token(operator_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn options_returns_active_roles_for_admin_and_forbids_operator(app: Application) {
    let name = unique_name("Inactive Role");
    let (inactive_id, _) = create_role(&app, &name, vec![]).await;
    app.put(&format!("/api/roles/{inactive_id}"))
        .token(admin_token())
        .json(json!({ "name": name, "active": false, "version": 0, "permissions": [] }))
        .await
        .assert_ok();

    let response = app.get("/api/roles/options").token(admin_token()).await;
    response.assert_ok();
    let options = response.json();
    let names: Vec<&str> = options
        .as_array()
        .expect("array")
        .iter()
        .filter_map(|role| role["name"].as_str())
        .collect();
    assert!(names.contains(&"Operator"));
    assert!(!names.contains(&name.as_str()));

    app.get("/api/roles/options")
        .token(operator_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn creates_role_and_persists_permissions(app: Application) {
    let name = unique_name("Company Role");
    let response = app
        .post("/api/roles")
        .token(admin_token())
        .json(json!({
            "name": format!("  {name}  "),
            "description": " Company team ",
            "permissions": ["COMPANY_VIEW", "COMPANY_EDIT", " COMPANY_VIEW "]
        }))
        .await;

    response.assert_created().assert_json(json!({
        "name": name,
        "description": "Company team",
        "active": true,
        "version": 0
    }));
    let body = response.json();
    let mut permissions: Vec<String> = body["permissions"]
        .as_array()
        .expect("permissions")
        .iter()
        .map(|value| value.as_str().expect("code").to_owned())
        .collect();
    permissions.sort();
    assert_eq!(permissions, vec!["COMPANY_EDIT".to_owned(), "COMPANY_VIEW".to_owned()]);
    let id = body["id"].as_str().expect("id").to_owned();
    app.assert_database_has(
        "auth_roles",
        json!({ "id": id, "name": name, "active": true, "version": 0 }),
    )
    .await;
    app.assert_database_has(
        "auth_role_permissions",
        json!({ "role_id": id, "module": "COMPANY", "action": "VIEW" }),
    )
    .await;
    app.assert_database_has(
        "auth_role_permissions",
        json!({ "role_id": id, "module": "COMPANY", "action": "EDIT" }),
    )
    .await;
}

#[laravel::test]
async fn create_rejects_invalid_permissions_and_duplicate_name(app: Application) {
    let name = unique_name("Invalid Role");

    app.post("/api/roles")
        .token(admin_token())
        .json(json!({ "name": name, "permissions": ["SALES_QUOTES_TELEPORT"] }))
        .await
        .assert_bad_request();

    app.post("/api/roles")
        .token(admin_token())
        .json(json!({ "name": name, "permissions": ["SALES_QUOTES_CREATE"] }))
        .await
        .assert_bad_request();

    let existing = unique_name("Existing Role");
    create_role(&app, &existing, vec![]).await;
    app.post("/api/roles")
        .token(admin_token())
        .json(json!({ "name": existing.to_uppercase(), "permissions": [] }))
        .await
        .assert_conflict();

    app.post("/api/roles")
        .token(admin_token())
        .json(json!({ "name": "   " }))
        .await
        .assert_bad_request();

    app.post("/api/roles")
        .token(operator_token())
        .json(json!({ "name": unique_name("Forbidden Role") }))
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn find_returns_role_or_error_cases(app: Application) {
    app.get("/api/roles/19d7455a-2972-3fa1-9e65-bb41a3c313af")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("name", "Operator")
        .assert_json_path("systemKey", "OPERATOR")
        .assert_json_path(
            "permissions",
            json!([
                "CONTACTS_CUSTOMERS_VIEW_DETAIL",
                "CONTACTS_CUSTOMERS_VIEW_LIST",
                "FINANCE_TREASURY_PAYABLES_ADVANCE",
                "FINANCE_TREASURY_PAYABLES_APPROVE_PAYMENT",
                "FINANCE_TREASURY_PAYABLES_PARTIAL_PAYMENT",
                "FINANCE_TREASURY_PAYABLES_PAY_ALL",
                "FINANCE_TREASURY_PAYABLES_PAY_DIRECT",
                "FINANCE_TREASURY_PAYABLES_PAY_WITH_VALIDATION",
                "FINANCE_TREASURY_PAYABLES_REFUND",
                "FINANCE_TREASURY_PAYABLES_REJECT_PAYMENT",
                "FINANCE_TREASURY_PAYABLES_VIEW_DEBT",
                "FINANCE_TREASURY_PAYABLES_VIEW_LIST",
                "FINANCE_TREASURY_PAYMENT_METHODS_VIEW_DETAIL",
                "FINANCE_TREASURY_PAYMENT_METHODS_VIEW_LIST",
                "FINANCE_TREASURY_RECEIVABLES_PARTIAL_PAYMENT",
                "FINANCE_TREASURY_RECEIVABLES_PAY_ALL",
                "FINANCE_TREASURY_RECEIVABLES_PAY_DIRECT",
                "FINANCE_TREASURY_RECEIVABLES_PAY_WITH_VALIDATION",
                "FINANCE_TREASURY_RECEIVABLES_VIEW_DEBT",
                "FINANCE_TREASURY_RECEIVABLES_VIEW_LIST",
                "SALES_ORDERS_VIEW_DETAIL",
                "SALES_ORDERS_VIEW_LIST",
                "SALES_QUOTES_VIEW_DETAIL",
                "SALES_QUOTES_VIEW_LIST"
            ]),
        );

    app.get(&format!("/api/roles/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();

    app.get("/api/roles/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();

    app.get("/api/roles/19d7455a-2972-3fa1-9e65-bb41a3c313af")
        .token(operator_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn updates_role_with_version_and_detects_conflicts(app: Application) {
    let name = unique_name("Update Role");
    let updated_name = unique_name("Updated Role");
    let (id, _) = create_role(&app, &name, vec!["COMPANY_VIEW"]).await;

    let response = app
        .put(&format!("/api/roles/{id}"))
        .token(admin_token())
        .json(json!({
            "name": updated_name,
            "description": "Updated",
            "active": true,
            "version": 0,
            "permissions": ["COMPANY_VIEW", "COMPANY_EDIT"]
        }))
        .await;
    response
        .assert_ok()
        .assert_json_path("name", &updated_name)
        .assert_json_path("version", 1);
    let mut permissions: Vec<String> = response.json()["permissions"]
        .as_array()
        .expect("permissions")
        .iter()
        .map(|value| value.as_str().expect("code").to_owned())
        .collect();
    permissions.sort();
    assert_eq!(permissions, vec!["COMPANY_EDIT".to_owned(), "COMPANY_VIEW".to_owned()]);

    app.assert_database_has("auth_roles", json!({ "id": id, "name": updated_name, "version": 1 }))
        .await;

    app.put(&format!("/api/roles/{id}"))
        .token(admin_token())
        .json(json!({ "name": updated_name, "permissions": [] }))
        .await
        .assert_bad_request();

    app.put(&format!("/api/roles/{id}"))
        .token(admin_token())
        .json(json!({ "name": updated_name, "version": 0, "permissions": [] }))
        .await
        .assert_conflict();

    app.put(&format!("/api/roles/{}", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "name": "Missing", "version": 0 }))
        .await
        .assert_not_found();

    app.put(&format!("/api/roles/{id}"))
        .token(operator_token())
        .json(json!({ "name": updated_name, "version": 1 }))
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn update_protects_system_role_and_rejects_deactivating_referenced_role(app: Application) {
    app.put("/api/roles/d74ac67a-3929-3101-b622-e5d901ee1d6e")
        .token(admin_token())
        .json(json!({ "name": "Changed", "active": true, "version": 0 }))
        .await
        .assert_conflict();

    let name = unique_name("Duplicate Role");
    create_role(&app, &name, vec![]).await;

    app.put("/api/roles/19d7455a-2972-3fa1-9e65-bb41a3c313af")
        .token(admin_token())
        .json(json!({ "name": "Operator", "active": false, "version": 0, "permissions": [] }))
        .await
        .assert_conflict();

    app.put("/api/roles/19d7455a-2972-3fa1-9e65-bb41a3c313af")
        .token(admin_token())
        .json(json!({ "name": name, "active": true, "version": 0, "permissions": [] }))
        .await
        .assert_conflict();
}

#[laravel::test]
async fn deletes_unreferenced_role_and_rejects_protected_or_missing(app: Application) {
    let name = unique_name("Delete Role");
    let (id, _) = create_role(&app, &name, vec![]).await;

    app.delete(&format!("/api/roles/{id}"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.assert_database_missing("auth_roles", json!({ "id": id })).await;

    app.delete("/api/roles/d74ac67a-3929-3101-b622-e5d901ee1d6e")
        .token(admin_token())
        .await
        .assert_conflict();
    app.delete("/api/roles/19d7455a-2972-3fa1-9e65-bb41a3c313af")
        .token(admin_token())
        .await
        .assert_conflict();
    app.delete(&format!("/api/roles/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.delete("/api/roles/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.delete(&format!("/api/roles/{id}"))
        .token(operator_token())
        .await
        .assert_forbidden();
}
