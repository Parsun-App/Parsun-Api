use app::features::platform::auth::user::application::mappers::user_mapper::to_response;
use app::features::platform::auth::user::domain::entity::user::User;
use app::features::platform::auth::user::domain::valueobjects::user_profile::Address;
use uuid::Uuid;

fn user() -> User {
    User {
        id: Uuid::new_v4(),
        email: "user@example.com".into(),
        user_name: "user".into(),
        password_hash: "secret".into(),
        role: "OPERATOR".into(),
        active: true,
        email_verified: false,
        first_name: "John".into(),
        last_name: "Doe".into(),
        address: Some(Address {
            street: Some("Main St".into()),
            city: Some("Caracas".into()),
            region: None,
            country: Some("Venezuela".into()),
            postal_code: Some("1010".into()),
        }),
        phone: Some("+582125551234".into()),
        role_id: Uuid::new_v4(),
        department_id: Some(Uuid::new_v4()),
        role_name: Some("Operator".into()),
        department_name: Some("Sales".into()),
        created_at: "2026-01-01T08:00:00".into(),
        updated_at: "2026-01-02T08:00:00".into(),
        photo_path: Some("users/photo.png".into()),
    }
}

#[test]
fn maps_all_user_fields_to_response() {
    let user = user();
    let response = to_response(&user, true, "en".to_owned());

    assert_eq!(response.id, user.id);
    assert_eq!(response.email, "user@example.com");
    assert_eq!(response.user_name, "user");
    assert_eq!(response.role, "OPERATOR");
    assert!(response.active);
    assert!(!response.email_verified);
    assert!(response.deletable);
    assert_eq!(response.first_name.as_deref(), Some("John"));
    assert_eq!(response.last_name.as_deref(), Some("Doe"));
    assert_eq!(
        response.address.as_ref().and_then(|address| address.city.as_deref()),
        Some("Caracas")
    );
    assert_eq!(response.phone.as_deref(), Some("+582125551234"));
    assert_eq!(response.role_id, user.role_id);
    assert_eq!(response.department_id, user.department_id);
    assert_eq!(response.role_name.as_deref(), Some("Operator"));
    assert_eq!(response.department_name.as_deref(), Some("Sales"));
    assert_eq!(response.created_at, "2026-01-01T08:00:00");
    assert_eq!(response.updated_at, "2026-01-02T08:00:00");
    assert_eq!(response.photo_path.as_deref(), Some("users/photo.png"));
    assert_eq!(response.language, "en");
}

#[test]
fn maps_non_deletable_user_flag() {
    let response = to_response(&user(), false, "es".to_owned());
    assert!(!response.deletable);
}
