use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_id, admin_token, operator_token, second_admin_token};
use crate::support::fixtures::unique_name;

const OPERATOR_ROLE_ID: &str = "19d7455a-2972-3fa1-9e65-bb41a3c313af";
const SYSTEM_ADMIN_ROLE_ID: &str = "d74ac67a-3929-3101-b622-e5d901ee1d6e";
const SALES_DEPARTMENT_ID: &str = "8da2543a-f781-3c76-a02d-eb5ee12fe7cd";
const ADMINISTRATION_DEPARTMENT_ID: &str = "039202ac-5005-397d-9d7f-3738bf175d13";
const SECOND_ADMIN_ID: &str = "34027983-63d3-3262-8564-6a91f3e56f77";

async fn create_user(app: &Application, email: &str, user_name: &str) -> String {
    let response = app
        .post("/api/users")
        .token(admin_token())
        .json(json!({
            "email": email,
            "userName": user_name,
            "password": "SecurePass123!",
            "firstName": "Test",
            "lastName": "User",
            "roleId": OPERATOR_ROLE_ID,
            "departmentId": SALES_DEPARTMENT_ID
        }))
        .await;
    response.assert_created();
    response.json()["id"].as_str().expect("user id").to_owned()
}

#[laravel::test]
async fn requires_authentication_to_list_users(app: Application) {
    app.get("/api/users").await.assert_unauthorized();
    app.post("/api/users")
        .json(json!({ "email": "no-token@example.com" }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn lists_users_with_search_and_pagination(app: Application) {
    let email = format!("listed-{}@example.com", Uuid::new_v4());
    let user_name = unique_name("listed-user");
    let id = create_user(&app, &email, &user_name).await;

    let response = app
        .get(&format!(
            "/api/users?search={email}&page=0&size=10&orderBy=email&orderDir=asc"
        ))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("number", 0)
        .assert_json_path("size", 10)
        .assert_json_count_at("content", 1)
        .assert_json_path("content.0.id", &id)
        .assert_json_path("content.0.email", &email)
        .assert_json_path("content.0.userName", &user_name)
        .assert_json_path("content.0.roleName", "Operator")
        .assert_json_path("content.0.departmentName", "Sales")
        .assert_json_path("content.0.deletable", true);

    let all = app.get("/api/users?size=100").token(admin_token()).await;
    all.assert_ok();
    let content = all.json()["content"].as_array().expect("content").clone();
    assert!(content.iter().all(|user| user["id"] != admin_id().to_string()));

    app.get("/api/users").token(operator_token()).await.assert_forbidden();
}

#[laravel::test]
async fn list_supports_active_filter(app: Application) {
    let email = format!("inactive-{}@example.com", Uuid::new_v4());
    let id = create_user(&app, &email, &unique_name("inactive-user")).await;
    app.put(&format!("/api/users/{id}"))
        .token(admin_token())
        .json(json!({
            "userName": "inactive-user",
            "firstName": "Test",
            "lastName": "User",
            "roleId": OPERATOR_ROLE_ID,
            "departmentId": SALES_DEPARTMENT_ID,
            "active": false
        }))
        .await
        .assert_ok();

    app.get(&format!("/api/users?search={email}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1);

    app.get(&format!("/api/users?search={email}&active=true"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 0);

    app.get(&format!("/api/users?search={email}&active=false"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1);
}

#[laravel::test]
async fn creates_user_and_rejects_invalid_or_duplicate_input(app: Application) {
    let email = format!("create-{}@example.com", Uuid::new_v4());
    let user_name = unique_name("create-user");
    let id = create_user(&app, &email, &user_name).await;
    app.assert_database_has(
        "users",
        json!({ "id": id, "email": email, "user_name": user_name, "active": true, "email_verified": false }),
    )
    .await;

    app.post("/api/users")
        .token(admin_token())
        .json(json!({
            "email": email,
            "userName": unique_name("duplicate-user"),
            "password": "SecurePass123!",
            "firstName": "Dup",
            "lastName": "User",
            "roleId": OPERATOR_ROLE_ID,
            "departmentId": SALES_DEPARTMENT_ID
        }))
        .await
        .assert_conflict();

    app.post("/api/users")
        .token(admin_token())
        .json(json!({
            "email": "invalid",
            "userName": unique_name("invalid"),
            "password": "SecurePass123!",
            "firstName": "Bad",
            "lastName": "Email",
            "roleId": OPERATOR_ROLE_ID,
            "departmentId": SALES_DEPARTMENT_ID
        }))
        .await
        .assert_bad_request();

    app.post("/api/users")
        .token(admin_token())
        .json(json!({
            "email": format!("weak-{}@example.com", Uuid::new_v4()),
            "userName": unique_name("weak"),
            "password": "weak",
            "firstName": "Weak",
            "lastName": "Pass",
            "roleId": OPERATOR_ROLE_ID,
            "departmentId": SALES_DEPARTMENT_ID
        }))
        .await
        .assert_bad_request();

    app.post("/api/users")
        .token(operator_token())
        .json(json!({
            "email": format!("forbidden-{}@example.com", Uuid::new_v4()),
            "userName": unique_name("forbidden"),
            "password": "SecurePass123!",
            "firstName": "Forbidden",
            "lastName": "User",
            "roleId": OPERATOR_ROLE_ID,
            "departmentId": SALES_DEPARTMENT_ID
        }))
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn find_returns_user_or_error_cases(app: Application) {
    app.get("/api/users/f6b1179f-d9cb-3ec1-b4be-a74baedc14f4")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("email", "operator@parsun.local")
        .assert_json_path("userName", "operator");

    app.get(&format!("/api/users/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();

    app.get("/api/users/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();

    app.get("/api/users/f6b1179f-d9cb-3ec1-b4be-a74baedc14f4")
        .token(operator_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn updates_user_profile_role_active_and_language(app: Application) {
    let email = format!("update-{}@example.com", Uuid::new_v4());
    let id = create_user(&app, &email, &unique_name("update-user")).await;

    app.put(&format!("/api/users/{id}"))
        .token(admin_token())
        .json(json!({
            "userName": "updated-user",
            "firstName": " Updated ",
            "lastName": " Person ",
            "phone": "+58 212-555-7777",
            "address": {
                "street": "New St",
                "city": "Caracas",
                "country": "Venezuela",
                "postalCode": "1010"
            },
            "roleId": OPERATOR_ROLE_ID,
            "departmentId": ADMINISTRATION_DEPARTMENT_ID,
            "active": false,
            "emailVerified": true,
            "language": "en"
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "id": id,
            "email": email,
            "userName": "updated-user",
            "firstName": "Updated",
            "lastName": "Person",
            "phone": "+582125557777",
            "roleName": "Operator",
            "departmentName": "Administration",
            "active": false,
            "emailVerified": true,
            "language": "en"
        }));

    app.assert_database_has(
        "users",
        json!({
            "id": id,
            "user_name": "updated-user",
            "first_name": "Updated",
            "last_name": "Person",
            "department_id": ADMINISTRATION_DEPARTMENT_ID,
            "active": false,
            "email_verified": true
        }),
    )
    .await;
    app.assert_database_has("auth_user_preferences", json!({ "user_id": id, "language": "en" }))
        .await;
}

#[laravel::test]
async fn update_rejects_invalid_missing_and_forbidden_cases(app: Application) {
    let email = format!("update-errors-{}@example.com", Uuid::new_v4());
    let id = create_user(&app, &email, &unique_name("update-errors")).await;

    let valid = json!({
        "userName": "updated-user",
        "firstName": "Updated",
        "lastName": "Person",
        "roleId": OPERATOR_ROLE_ID,
        "departmentId": SALES_DEPARTMENT_ID
    });

    let mut body = valid.clone();
    body["roleId"] = json!(null);
    app.put(&format!("/api/users/{id}"))
        .token(admin_token())
        .json(body)
        .await
        .assert_bad_request();

    let mut body = valid.clone();
    body["userName"] = json!("a");
    app.put(&format!("/api/users/{id}"))
        .token(admin_token())
        .json(body)
        .await
        .assert_bad_request();

    app.put(&format!("/api/users/{}", Uuid::new_v4()))
        .token(admin_token())
        .json(valid.clone())
        .await
        .assert_not_found();

    app.put("/api/users/not-a-uuid")
        .token(admin_token())
        .json(valid.clone())
        .await
        .assert_bad_request();

    app.put(&format!("/api/users/{id}"))
        .token(operator_token())
        .json(valid)
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn update_protects_last_active_system_administrator(app: Application) {
    app.put(&format!("/api/users/{SECOND_ADMIN_ID}"))
        .token(admin_token())
        .json(json!({
            "userName": "admin",
            "firstName": "Admin",
            "lastName": "Administrator",
            "roleId": SYSTEM_ADMIN_ROLE_ID,
            "departmentId": ADMINISTRATION_DEPARTMENT_ID,
            "active": false
        }))
        .await
        .assert_ok()
        .assert_json_path("active", false);

    app.put(&format!("/api/users/{}", admin_id()))
        .token(admin_token())
        .json(json!({
            "userName": "gabriel",
            "firstName": "Gabriel",
            "lastName": "Administrator",
            "roleId": SYSTEM_ADMIN_ROLE_ID,
            "departmentId": ADMINISTRATION_DEPARTMENT_ID,
            "active": false
        }))
        .await
        .assert_conflict();

    app.put(&format!("/api/users/{}", admin_id()))
        .token(admin_token())
        .json(json!({
            "userName": "gabriel",
            "firstName": "Gabriel",
            "lastName": "Administrator",
            "roleId": OPERATOR_ROLE_ID,
            "departmentId": ADMINISTRATION_DEPARTMENT_ID,
            "active": true
        }))
        .await
        .assert_conflict();
}

#[laravel::test]
async fn deletes_user_and_rejects_missing_invalid_or_forbidden(app: Application) {
    let email = format!("delete-{}@example.com", Uuid::new_v4());
    let id = create_user(&app, &email, &unique_name("delete-user")).await;

    app.delete(&format!("/api/users/{id}"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.assert_database_missing("users", json!({ "id": id })).await;

    app.delete(&format!("/api/users/{id}"))
        .token(admin_token())
        .await
        .assert_not_found();

    app.delete("/api/users/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();

    app.delete("/api/users/f6b1179f-d9cb-3ec1-b4be-a74baedc14f4")
        .token(operator_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn update_email_requires_permission_and_valid_unique_email(app: Application) {
    let email = format!("email-{}@example.com", Uuid::new_v4());
    let id = create_user(&app, &email, &unique_name("email-user")).await;

    app.put(&format!("/api/users/{id}/email"))
        .token(operator_token())
        .json(json!({ "email": format!("forbidden-{}@example.com", Uuid::new_v4()) }))
        .await
        .assert_forbidden();

    app.put(&format!("/api/users/{id}/email"))
        .token(admin_token())
        .json(json!({ "email": "not-an-email" }))
        .await
        .assert_bad_request();

    app.put(&format!("/api/users/{id}/email"))
        .token(admin_token())
        .json(json!({ "email": " " }))
        .await
        .assert_bad_request();

    app.put(&format!("/api/users/{id}/email"))
        .token(admin_token())
        .json(json!({ "email": "admin@gmail.com" }))
        .await
        .assert_conflict();

    let new_email = format!("email-updated-{}@example.com", Uuid::new_v4());
    app.put(&format!("/api/users/{id}/email"))
        .token(admin_token())
        .json(json!({ "email": format!("  {}  ", new_email.to_uppercase()) }))
        .await
        .assert_ok()
        .assert_json_path("email", &new_email)
        .assert_json_path("emailVerified", false);

    app.assert_database_has(
        "users",
        json!({ "id": id, "email": new_email, "email_verified": false }),
    )
    .await;

    app.put(&format!("/api/users/{}/email", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "email": format!("missing-{}@example.com", Uuid::new_v4()) }))
        .await
        .assert_not_found();

    app.put(&format!("/api/users/{id}/email"))
        .token(admin_token())
        .json(json!({ "email": new_email }))
        .await
        .assert_ok();
}

#[laravel::test]
async fn update_password_requires_permission_and_valid_password(app: Application) {
    let email = format!("password-{}@example.com", Uuid::new_v4());
    let id = create_user(&app, &email, &unique_name("password-user")).await;

    app.put(&format!("/api/users/{id}/password"))
        .token(operator_token())
        .json(json!({ "password": "NewPass123!" }))
        .await
        .assert_forbidden();

    app.put(&format!("/api/users/{id}/password"))
        .token(admin_token())
        .json(json!({ "password": "weak" }))
        .await
        .assert_bad_request();

    app.put(&format!("/api/users/{}/password", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "password": "NewPass123!" }))
        .await
        .assert_not_found();

    app.put(&format!("/api/users/{id}/password"))
        .token(admin_token())
        .json(json!({ "password": "NewPass123!" }))
        .await
        .assert_ok()
        .assert_json_path("email", &email);

    app.post("/api/auth/login")
        .json(json!({ "email": email, "password": "NewPass123!" }))
        .await
        .assert_ok();

    let _second_token = second_admin_token();
}
