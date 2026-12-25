use app::features::platform::auth::user::domain::entity::user::User;
use uuid::Uuid;

fn user(active: bool) -> User {
    User {
        id: Uuid::new_v4(),
        email: "user@example.com".into(),
        user_name: "user".into(),
        password_hash: "hash".into(),
        role: "OPERATOR".into(),
        active,
        email_verified: false,
        first_name: "First".into(),
        last_name: "Last".into(),
        address: None,
        phone: None,
        role_id: Uuid::new_v4(),
        department_id: Some(Uuid::new_v4()),
        role_name: None,
        department_name: None,
        created_at: "2026-01-01T08:00:00".into(),
        updated_at: "2026-01-01T08:00:00".into(),
        photo_path: None,
    }
}

#[test]
fn only_active_users_can_authenticate() {
    assert!(user(true).can_authenticate());
    assert!(!user(false).can_authenticate());
}
