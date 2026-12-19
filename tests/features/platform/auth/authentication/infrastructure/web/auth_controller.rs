use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_id, admin_token, operator_token, token_for};

const ADMIN_PASSWORD: &str = "49510561Gabriel.";

#[laravel::test]
async fn login_returns_tokens_and_persists_refresh_token(app: Application) {
    let response = app
        .post("/api/auth/login")
        .json(json!({ "email": "gabriel@gmail.com", "password": ADMIN_PASSWORD }))
        .await;

    response
        .assert_ok()
        .assert_json_path("tokenType", "Bearer")
        .assert_json_path("expiresIn", 900_000)
        .assert_json_path("mfaRequired", false)
        .assert_json_path("entity.email", "gabriel@gmail.com")
        .assert_json_path("entity.userName", "gabriel")
        .assert_json_path("entity.role", "SUPER_ADMIN")
        .assert_json_path("entity.type", "USER")
        .assert_json_path("entity.active", true);
    assert!(response.json()["challengeToken"].is_null());
    assert!(!response.json()["accessToken"].as_str().expect("token").is_empty());
    let refresh_token = response.json()["refreshToken"]
        .as_str()
        .expect("refresh token")
        .to_owned();

    app.assert_database_has(
        "refresh_tokens",
        json!({
            "subject_id": admin_id().to_string(),
            "token": refresh_token,
            "revoked": false
        }),
    )
    .await;
}

#[laravel::test]
async fn login_normalizes_email_case_and_whitespace(app: Application) {
    app.post("/api/auth/login")
        .json(json!({ "email": "  GABRIEL@GMAIL.COM  ", "password": ADMIN_PASSWORD }))
        .await
        .assert_ok()
        .assert_json_path("entity.email", "gabriel@gmail.com");
}

#[laravel::test]
async fn login_rejects_missing_fields_with_bad_request(app: Application) {
    app.post("/api/auth/login")
        .json(json!({ "password": ADMIN_PASSWORD }))
        .await
        .assert_bad_request()
        .assert_json_path("message", "El correo electrónico es obligatorio");

    app.post("/api/auth/login")
        .json(json!({ "email": "gabriel@gmail.com" }))
        .await
        .assert_bad_request()
        .assert_json_path("message", "La contraseña es obligatoria");

    app.post("/api/auth/login")
        .json(json!({ "email": "  ", "password": ADMIN_PASSWORD }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn login_rejects_invalid_credentials_and_unknown_user(app: Application) {
    app.post("/api/auth/login")
        .json(json!({ "email": "gabriel@gmail.com", "password": "wrong-password" }))
        .await
        .assert_unauthorized()
        .assert_json_path("message", "El correo electrónico o la contraseña no son correctos");

    app.post("/api/auth/login")
        .json(json!({ "email": "nobody@example.com", "password": ADMIN_PASSWORD }))
        .await
        .assert_unauthorized()
        .assert_json_path("message", "El correo electrónico o la contraseña no son correctos");
}

#[laravel::test]
async fn login_rejects_inactive_account(app: Application) {
    let id = admin_id();
    laravel::db::query!("UPDATE users SET active = false WHERE id = {id}")
        .update()
        .await
        .expect("deactivate");

    app.post("/api/auth/login")
        .json(json!({ "email": "gabriel@gmail.com", "password": ADMIN_PASSWORD }))
        .await
        .assert_unauthorized()
        .assert_json_path("message", "La cuenta no está activa");
}

#[laravel::test]
async fn refresh_rotates_refresh_token_and_revokes_previous(app: Application) {
    let login = app
        .post("/api/auth/login")
        .json(json!({ "email": "gabriel@gmail.com", "password": ADMIN_PASSWORD }))
        .await;
    login.assert_ok();
    let old_refresh = login.json()["refreshToken"].as_str().expect("refresh").to_owned();

    let refreshed = app
        .post("/api/auth/refresh")
        .json(json!({ "refreshToken": old_refresh }))
        .await;
    refreshed
        .assert_ok()
        .assert_json_path("tokenType", "Bearer")
        .assert_json_path("entity.email", "gabriel@gmail.com");
    let new_refresh = refreshed.json()["refreshToken"]
        .as_str()
        .expect("new refresh")
        .to_owned();
    assert_ne!(old_refresh, new_refresh);

    app.assert_database_has("refresh_tokens", json!({ "token": old_refresh, "revoked": true }))
        .await;
    app.assert_database_has("refresh_tokens", json!({ "token": new_refresh, "revoked": false }))
        .await;

    app.post("/api/auth/refresh")
        .json(json!({ "refreshToken": old_refresh }))
        .await
        .assert_unauthorized()
        .assert_json_path("message", "El token de renovación no es válido");
}

#[laravel::test]
async fn refresh_rejects_missing_unknown_and_inactive_tokens(app: Application) {
    app.post("/api/auth/refresh")
        .json(json!({}))
        .await
        .assert_unauthorized();

    app.post("/api/auth/refresh")
        .json(json!({ "refreshToken": "unknown-token" }))
        .await
        .assert_unauthorized();

    let login = app
        .post("/api/auth/login")
        .json(json!({ "email": "gabriel@gmail.com", "password": ADMIN_PASSWORD }))
        .await;
    login.assert_ok();
    let refresh = login.json()["refreshToken"].as_str().expect("refresh").to_owned();
    let id = admin_id();
    laravel::db::query!("UPDATE users SET active = false WHERE id = {id}")
        .update()
        .await
        .expect("deactivate");

    app.post("/api/auth/refresh")
        .json(json!({ "refreshToken": refresh }))
        .await
        .assert_unauthorized()
        .assert_json_path("message", "La cuenta no está activa");
}

#[laravel::test]
async fn logout_revokes_refresh_token_and_is_idempotent(app: Application) {
    let login = app
        .post("/api/auth/login")
        .json(json!({ "email": "gabriel@gmail.com", "password": ADMIN_PASSWORD }))
        .await;
    login.assert_ok();
    let refresh = login.json()["refreshToken"].as_str().expect("refresh").to_owned();

    app.post("/api/auth/logout")
        .json(json!({ "refreshToken": refresh }))
        .await
        .assert_no_content();
    app.assert_database_has("refresh_tokens", json!({ "token": refresh, "revoked": true }))
        .await;

    app.post("/api/auth/refresh")
        .json(json!({ "refreshToken": refresh }))
        .await
        .assert_unauthorized();

    app.post("/api/auth/logout").json(json!({})).await.assert_no_content();
}

#[laravel::test]
async fn profile_requires_authentication_and_returns_current_user(app: Application) {
    app.get("/api/auth/profile").await.assert_unauthorized();

    app.get("/api/auth/profile")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({
            "id": admin_id().to_string(),
            "email": "gabriel@gmail.com",
            "userName": "gabriel",
            "role": "SUPER_ADMIN",
            "active": true,
            "emailVerified": true,
            "deletable": true,
            "firstName": "Gabriel",
            "lastName": "Administrator",
            "roleName": "System administrator",
            "departmentName": "Administration",
            "language": "es"
        }))
        .assert_json_path("photoPath", serde_json::Value::Null);
}

#[laravel::test]
async fn profile_returns_operator_role_and_department(app: Application) {
    app.get("/api/auth/profile")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("email", "operator@parsun.local")
        .assert_json_path("role", "OPERATOR")
        .assert_json_path("roleName", "Operator")
        .assert_json_path("departmentName", "Sales")
        .assert_json_path("language", "es");
}

#[laravel::test]
async fn inactive_user_token_is_rejected_immediately(app: Application) {
    let login = app
        .post("/api/auth/login")
        .json(json!({ "email": "gabriel@gmail.com", "password": ADMIN_PASSWORD }))
        .await;
    login.assert_ok();
    let access_token = login.json()["accessToken"].as_str().expect("access token").to_owned();

    app.get("/api/auth/profile")
        .token(access_token.clone())
        .await
        .assert_ok();

    let id = admin_id();
    laravel::db::query!("UPDATE users SET active = false WHERE id = {id}")
        .update()
        .await
        .expect("deactivate");

    app.get("/api/auth/profile")
        .token(access_token)
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn profile_returns_not_found_for_missing_user(app: Application) {
    let token = token_for(Uuid::new_v4(), "ghost@example.com", "OPERATOR");
    app.get("/api/auth/profile").token(token).await.assert_not_found();
}
