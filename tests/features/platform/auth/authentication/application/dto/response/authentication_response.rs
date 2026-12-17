use app::features::platform::auth::authentication::application::dto::response::{
    AuthenticatedEntityResponse, AuthenticationResponse,
};
use uuid::Uuid;

#[test]
fn serializes_authentication_response_in_camel_case() {
    let response = AuthenticationResponse {
        access_token: "access".into(),
        refresh_token: "refresh".into(),
        token_type: "Bearer".into(),
        expires_in: 900_000,
        entity: Some(AuthenticatedEntityResponse {
            id: Uuid::parse_str("7f1fe22a-69d9-3c6d-862f-213e6bfb631f").expect("uuid"),
            email: "gabriel@gmail.com".into(),
            user_name: "gabriel".into(),
            kind: "USER".into(),
            role: "SUPER_ADMIN".into(),
            active: true,
            created_at: "2026-01-01T08:00:00".into(),
            updated_at: "2026-01-01T08:00:00".into(),
            photo_path: None,
        }),
        mfa_required: false,
        challenge_token: None,
    };

    let value = serde_json::to_value(&response).expect("serialize");

    assert_eq!(value["accessToken"], "access");
    assert_eq!(value["refreshToken"], "refresh");
    assert_eq!(value["tokenType"], "Bearer");
    assert_eq!(value["expiresIn"], 900_000);
    assert_eq!(value["mfaRequired"], false);
    assert_eq!(value["entity"]["userName"], "gabriel");
    assert_eq!(value["entity"]["type"], "USER");
    assert_eq!(value["entity"]["email"], "gabriel@gmail.com");
    assert_eq!(value["entity"]["active"], true);
    assert!(value["entity"]["photoPath"].is_null());
}

#[test]
fn serializes_authentication_response_without_entity() {
    let response = AuthenticationResponse {
        access_token: "access".into(),
        refresh_token: "refresh".into(),
        token_type: "Bearer".into(),
        expires_in: 900_000,
        entity: None,
        mfa_required: true,
        challenge_token: Some("challenge".into()),
    };

    let value = serde_json::to_value(&response).expect("serialize");

    assert_eq!(value["mfaRequired"], true);
    assert_eq!(value["challengeToken"], "challenge");
    assert!(value["entity"].is_null());
}
