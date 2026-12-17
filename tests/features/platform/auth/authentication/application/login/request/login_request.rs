use app::features::platform::auth::authentication::application::login::request::LoginRequest;

#[test]
fn deserializes_login_request_accepting_missing_fields() {
    let request: LoginRequest = serde_json::from_str(r#"{"email":"gabriel@gmail.com"}"#).expect("deserialize");

    assert_eq!(request.email.as_deref(), Some("gabriel@gmail.com"));
    assert!(request.password.is_none());

    let empty: LoginRequest = serde_json::from_str("{}").expect("deserialize");
    assert!(empty.email.is_none());
    assert!(empty.password.is_none());
}
