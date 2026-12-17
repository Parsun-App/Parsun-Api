use app::features::platform::auth::mfa::application::ports::out::mfa_store::MfaStore;
use app::features::platform::auth::mfa::infrastructure::persistence::adapters::postgres_mfa_store::PostgresMfaStore;
use app::features::platform::auth::user::verification::domain::services::verification_tokens;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_id, admin_token, operator_token};

const ADMIN_PASSWORD: &str = "49510561Gabriel.";

#[laravel::test]
async fn requires_authentication_for_mfa_endpoints(app: Application) {
    app.get("/api/auth/mfa").await.assert_unauthorized();
    app.post("/api/auth/mfa/setup")
        .json(json!({ "password": ADMIN_PASSWORD }))
        .await
        .assert_unauthorized();
    app.post("/api/auth/mfa/enable")
        .json(json!({ "code": "123456" }))
        .await
        .assert_unauthorized();
    app.post("/api/auth/mfa/disable")
        .json(json!({ "password": ADMIN_PASSWORD, "code": "123456" }))
        .await
        .assert_unauthorized();
    app.post("/api/auth/mfa/verify")
        .json(json!({ "challengeToken": "x", "code": "123456" }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn status_reports_disabled_for_new_account(app: Application) {
    app.get("/api/auth/mfa")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_json(json!({
            "enabled": false,
            "recoveryCodesRemaining": 0
        }));
}

#[laravel::test]
async fn status_reports_enabled_account_from_seeded_row(app: Application) {
    let subject_id = operator_token_subject();
    let hashes = format!("a,b");
    laravel::db::query!(
        "INSERT INTO auth_mfa (subject_id, enabled, recovery_hashes)
         VALUES ({subject_id}, true, {hashes})"
    )
    .insert()
    .await
    .expect("seed mfa");

    app.get("/api/auth/mfa")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json(json!({
            "enabled": true,
            "recoveryCodesRemaining": 2
        }));
}

fn operator_token_subject() -> String {
    Uuid::parse_str("f6b1179f-d9cb-3ec1-b4be-a74baedc14f4")
        .expect("uuid")
        .to_string()
}

#[laravel::test]
async fn setup_validates_password_and_reports_store_failure(app: Application) {
    app.post("/api/auth/mfa/setup")
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_bad_request();

    // Current store insert violates auth_mfa.recovery_hashes NOT NULL.
    app.post("/api/auth/mfa/setup")
        .token(admin_token())
        .json(json!({ "password": ADMIN_PASSWORD }))
        .await
        .assert_internal_server_error();
}

#[laravel::test]
async fn enable_validates_code_and_reports_store_failure(app: Application) {
    app.post("/api/auth/mfa/enable")
        .token(admin_token())
        .json(json!({ "code": " " }))
        .await
        .assert_bad_request();

    app.post("/api/auth/mfa/enable")
        .token(admin_token())
        .json(json!({ "code": "123456" }))
        .await
        .assert_internal_server_error();
}

#[laravel::test]
async fn disable_validates_required_fields(app: Application) {
    app.post("/api/auth/mfa/disable")
        .token(admin_token())
        .json(json!({ "password": ADMIN_PASSWORD }))
        .await
        .assert_bad_request();
    app.post("/api/auth/mfa/disable")
        .token(admin_token())
        .json(json!({ "code": "123456" }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn verify_validates_input_and_challenge_then_issues_tokens(app: Application) {
    app.post("/api/auth/mfa/verify")
        .token(admin_token())
        .json(json!({ "code": "123456" }))
        .await
        .assert_bad_request();
    app.post("/api/auth/mfa/verify")
        .token(admin_token())
        .json(json!({ "challengeToken": "challenge" }))
        .await
        .assert_bad_request();
    app.post("/api/auth/mfa/verify")
        .token(admin_token())
        .json(json!({ "challengeToken": "unknown", "code": "123456" }))
        .await
        .assert_unauthorized();

    let challenge = format!("challenge-{}", Uuid::new_v4());
    let store = PostgresMfaStore::new();
    let subject_id = admin_id().to_string();
    let challenge_hash = verification_tokens::hash(&challenge);
    let expires = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("time")
        .as_secs() as i64
        + 300;
    laravel::db::query!(
        "INSERT INTO auth_mfa
            (subject_id, enabled, recovery_hashes, challenge_hash, challenge_expires_at, failures, last_step)
         VALUES ({subject_id}, true, 'seed', {challenge_hash}, to_timestamp({expires}), 0, -1)"
    )
    .insert()
    .await
    .expect("seed mfa challenge");

    let response = app
        .post("/api/auth/mfa/verify")
        .token(admin_token())
        .json(json!({ "challengeToken": challenge, "code": "123456" }))
        .await;
    response
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_json_path("tokenType", "Bearer")
        .assert_json_path("entity.email", "gabriel@gmail.com")
        .assert_json_path("mfaRequired", false);

    let stored = store.find(&subject_id).await.expect("query").expect("account");
    assert!(stored.challenge_hash.is_none());
    assert!(stored.challenge_expires_at.is_none());
}
