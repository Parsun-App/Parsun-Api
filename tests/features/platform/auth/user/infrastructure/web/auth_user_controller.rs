use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_id, admin_token, operator_token, parse_id};
use crate::support::fixtures::unique_name;

const ADMIN_PASSWORD: &str = "49510561Gabriel.";

#[laravel::test]
async fn register_requires_authentication(app: Application) {
    app.post("/api/auth/register")
        .json(json!({ "email": "new@example.com" }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn register_creates_user_and_default_preferences(app: Application) {
    let email = format!("register-{}@example.com", Uuid::new_v4());
    let user_name = unique_name("register-user");

    let response = app
        .post("/api/auth/register")
        .token(admin_token())
        .json(json!({
            "email": email,
            "userName": user_name,
            "password": "SecurePass123!",
            "firstName": " New ",
            "lastName": " User ",
            "phone": "+58 212-555-1234",
            "address": {
                "street": " Main St ",
                "city": "Caracas",
                "country": "Venezuela",
                "postalCode": "1010"
            },
            "roleId": "19d7455a-2972-3fa1-9e65-bb41a3c313af",
            "departmentId": "8da2543a-f781-3c76-a02d-eb5ee12fe7cd",
            "language": "en"
        }))
        .await;

    response.assert_created().assert_json(json!({
        "email": email,
        "userName": user_name,
        "role": "OPERATOR",
        "active": true,
        "emailVerified": false,
        "deletable": true,
        "firstName": "New",
        "lastName": "User",
        "phone": "+582125551234",
        "roleId": "19d7455a-2972-3fa1-9e65-bb41a3c313af",
        "departmentId": "8da2543a-f781-3c76-a02d-eb5ee12fe7cd",
        "roleName": "Operator",
        "departmentName": "Sales",
        "language": "en"
    }));
    let id = response.json()["id"].as_str().expect("id").to_owned();
    app.assert_database_has(
        "users",
        json!({
            "id": id,
            "email": email,
            "user_name": user_name,
            "role": "OPERATOR",
            "active": true,
            "email_verified": false,
            "first_name": "New",
            "last_name": "User",
            "phone": "+582125551234"
        }),
    )
    .await;
    app.assert_database_has(
        "auth_user_preferences",
        json!({ "user_id": id, "language": "en", "theme_mode": "system" }),
    )
    .await;

    app.post("/api/auth/login")
        .json(json!({ "email": email, "password": "SecurePass123!" }))
        .await
        .assert_ok()
        .assert_json_path("entity.email", email);
}

#[laravel::test]
async fn register_rejects_invalid_input_duplicates_and_forbidden_operator(app: Application) {
    let valid = json!({
        "email": format!("invalid-{}@example.com", Uuid::new_v4()),
        "userName": unique_name("register"),
        "password": "SecurePass123!",
        "firstName": "New",
        "lastName": "User",
        "roleId": "19d7455a-2972-3fa1-9e65-bb41a3c313af",
        "departmentId": "8da2543a-f781-3c76-a02d-eb5ee12fe7cd"
    });

    let mut body = valid.clone();
    body["email"] = json!("not-an-email");
    app.post("/api/auth/register")
        .token(admin_token())
        .json(body)
        .await
        .assert_bad_request();

    let mut body = valid.clone();
    body["password"] = json!("weak");
    app.post("/api/auth/register")
        .token(admin_token())
        .json(body)
        .await
        .assert_bad_request();

    let mut body = valid.clone();
    body["roleId"] = json!(null);
    app.post("/api/auth/register")
        .token(admin_token())
        .json(body)
        .await
        .assert_bad_request();

    let mut body = valid.clone();
    body["language"] = json!("fr");
    app.post("/api/auth/register")
        .token(admin_token())
        .json(body)
        .await
        .assert_bad_request();

    app.post("/api/auth/register")
        .token(admin_token())
        .json(json!({
            "email": "admin@gmail.com",
            "userName": unique_name("duplicate"),
            "password": "SecurePass123!",
            "firstName": "Dup",
            "lastName": "User",
            "roleId": "19d7455a-2972-3fa1-9e65-bb41a3c313af",
            "departmentId": "8da2543a-f781-3c76-a02d-eb5ee12fe7cd"
        }))
        .await
        .assert_conflict();

    app.post("/api/auth/register")
        .token(operator_token())
        .json(valid)
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn update_profile_updates_own_profile_and_language(app: Application) {
    app.put("/api/auth/profile")
        .json(json!({ "userName": "x" }))
        .await
        .assert_unauthorized();

    app.put("/api/auth/profile")
        .token(admin_token())
        .json(json!({
            "userName": "gabriel.updated",
            "firstName": " Gabriel ",
            "lastName": " Updated ",
            "phone": "+58 (212) 555-9999",
            "address": {
                "street": "New St",
                "city": "Valencia",
                "region": "Carabobo",
                "country": "Venezuela",
                "postalCode": "2001"
            },
            "language": "en"
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "id": admin_id().to_string(),
            "userName": "gabriel.updated",
            "firstName": "Gabriel",
            "lastName": "Updated",
            "phone": "+582125559999",
            "language": "en"
        }));

    app.assert_database_has(
        "users",
        json!({
            "id": admin_id().to_string(),
            "user_name": "gabriel.updated",
            "first_name": "Gabriel",
            "last_name": "Updated",
            "phone": "+582125559999"
        }),
    )
    .await;
    app.assert_database_has(
        "auth_user_preferences",
        json!({ "user_id": admin_id().to_string(), "language": "en" }),
    )
    .await;
}

#[laravel::test]
async fn update_profile_rejects_invalid_input(app: Application) {
    app.put("/api/auth/profile")
        .token(admin_token())
        .json(json!({
            "userName": "gabriel",
            "firstName": "Gabriel",
            "lastName": "Administrator",
            "language": "fr"
        }))
        .await
        .assert_bad_request();

    app.put("/api/auth/profile")
        .token(admin_token())
        .json(json!({
            "userName": "a",
            "firstName": "Gabriel",
            "lastName": "Administrator"
        }))
        .await
        .assert_bad_request();

    app.put("/api/auth/profile")
        .token(admin_token())
        .json(json!({
            "userName": "gabriel",
            "firstName": "Gabriel",
            "lastName": "Administrator",
            "phone": "invalid-phone"
        }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn change_password_validates_and_updates_credentials(app: Application) {
    app.patch("/api/auth/change-password")
        .json(json!({ "currentPassword": ADMIN_PASSWORD, "password": "NewPass123!" }))
        .await
        .assert_unauthorized();

    app.patch("/api/auth/change-password")
        .token(admin_token())
        .json(json!({ "password": "NewPass123!" }))
        .await
        .assert_unauthorized();

    app.patch("/api/auth/change-password")
        .token(admin_token())
        .json(json!({ "currentPassword": "wrong", "password": "NewPass123!" }))
        .await
        .assert_unauthorized();

    app.patch("/api/auth/change-password")
        .token(admin_token())
        .json(json!({ "currentPassword": ADMIN_PASSWORD, "password": "weak" }))
        .await
        .assert_bad_request();

    app.patch("/api/auth/change-password")
        .token(admin_token())
        .json(json!({ "currentPassword": ADMIN_PASSWORD, "password": "NewPass123!" }))
        .await
        .assert_ok()
        .assert_json_path("email", "gabriel@gmail.com");

    app.post("/api/auth/login")
        .json(json!({ "email": "gabriel@gmail.com", "password": ADMIN_PASSWORD }))
        .await
        .assert_unauthorized();
    app.post("/api/auth/login")
        .json(json!({ "email": "gabriel@gmail.com", "password": "NewPass123!" }))
        .await
        .assert_ok();
}

#[laravel::test]
async fn change_email_validates_conflicts_and_updates_email(app: Application) {
    app.patch("/api/auth/profile/email")
        .json(json!({ "currentEmail": "gabriel@gmail.com", "email": "new@example.com" }))
        .await
        .assert_unauthorized();

    app.patch("/api/auth/profile/email")
        .token(admin_token())
        .json(json!({ "email": "new@example.com" }))
        .await
        .assert_unauthorized();

    app.patch("/api/auth/profile/email")
        .token(admin_token())
        .json(json!({ "currentEmail": "wrong@example.com", "email": "new@example.com" }))
        .await
        .assert_unauthorized();

    app.patch("/api/auth/profile/email")
        .token(admin_token())
        .json(json!({ "currentEmail": "gabriel@gmail.com", "email": "not-an-email" }))
        .await
        .assert_bad_request();

    app.patch("/api/auth/profile/email")
        .token(admin_token())
        .json(json!({ "currentEmail": "gabriel@gmail.com", "email": " " }))
        .await
        .assert_bad_request();

    app.patch("/api/auth/profile/email")
        .token(admin_token())
        .json(json!({ "currentEmail": "gabriel@gmail.com", "email": "admin@gmail.com" }))
        .await
        .assert_conflict();

    let new_email = format!("changed-{}@example.com", Uuid::new_v4());
    app.patch("/api/auth/profile/email")
        .token(admin_token())
        .json(json!({ "currentEmail": "GABRIEL@GMAIL.COM", "email": new_email }))
        .await
        .assert_ok()
        .assert_json_path("email", &new_email)
        .assert_json_path("emailVerified", false);

    app.assert_database_has(
        "users",
        json!({ "id": admin_id().to_string(), "email": new_email, "email_verified": false }),
    )
    .await;
    assert_eq!(parse_id(&admin_id().to_string()), admin_id());
}
