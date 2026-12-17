use app::features::platform::auth::authentication::domain::entity::authenticable::JwtUser;
use laravel::auth::Authenticatable;
use uuid::Uuid;

fn user() -> JwtUser {
    JwtUser {
        id: Uuid::parse_str("7f1fe22a-69d9-3c6d-862f-213e6bfb631f").expect("uuid"),
        email: "gabriel@gmail.com".to_owned(),
        role: "SUPER_ADMIN".to_owned(),
    }
}

#[test]
fn exposes_id_as_string_and_no_password_or_remember_token() {
    let user = user();

    assert_eq!(user.auth_id(), "7f1fe22a-69d9-3c6d-862f-213e6bfb631f");
    assert!(user.auth_password().is_none());
    assert!(user.remember_token().is_none());
}
