use app::features::platform::auth::user::domain::entity::user::User;
use app::features::platform::auth::user::domain::repository::user_repository::UserRepository;
use app::features::platform::auth::user::domain::valueobjects::user_profile::Address;
use app::features::platform::auth::user::infrastructure::persistence::adapters::postgres_user_repository::PostgresUserRepository;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_id, operator_id};
use crate::support::fixtures::unique_name;

fn new_user(email: &str, role_id: Uuid, department_id: Uuid) -> User {
    User {
        id: Uuid::new_v4(),
        email: email.to_owned(),
        user_name: unique_name("adapter-user").chars().take(100).collect(),
        password_hash: "hash".into(),
        role: "OPERATOR".into(),
        active: true,
        email_verified: false,
        first_name: "Adapter".into(),
        last_name: "User".into(),
        address: Some(Address {
            street: Some("Main St".into()),
            city: Some("Caracas".into()),
            region: None,
            country: Some("Venezuela".into()),
            postal_code: Some("1010".into()),
        }),
        phone: Some("+582125551234".into()),
        role_id,
        department_id: Some(department_id),
        role_name: None,
        department_name: None,
        created_at: String::new(),
        updated_at: String::new(),
        photo_path: None,
    }
}

fn role_id() -> Uuid {
    Uuid::parse_str("19d7455a-2972-3fa1-9e65-bb41a3c313af").expect("uuid")
}

fn department_id() -> Uuid {
    Uuid::parse_str("8da2543a-f781-3c76-a02d-eb5ee12fe7cd").expect("uuid")
}

#[laravel::test]
async fn creates_finds_updates_and_deletes_user(_app: Application) {
    let repository = PostgresUserRepository::new();
    let email = format!("{}@example.com", Uuid::new_v4());
    let mut user = new_user(&email, role_id(), department_id());

    let saved = repository.save(&user, true).await.expect("created");
    assert_eq!(saved.id, user.id);
    assert_eq!(saved.email, email);
    assert_eq!(saved.role_name.as_deref(), Some("Operator"));
    assert_eq!(saved.department_name.as_deref(), Some("Sales"));
    assert_eq!(
        saved.address.as_ref().and_then(|address| address.city.as_deref()),
        Some("Caracas")
    );
    assert!(repository.exists_by_email(&email.to_uppercase()).await.expect("exists"));
    assert_eq!(
        repository.find_by_email(&email).await.expect("query").expect("user").id,
        user.id
    );

    user.user_name = "updated-user".into();
    user.active = false;
    user.email_verified = true;
    saved_or_updated(&repository, &user).await;
    let updated = repository.find_by_id(user.id).await.expect("query").expect("user");
    assert_eq!(updated.user_name, "updated-user");
    assert!(!updated.active);
    assert!(updated.email_verified);

    repository
        .update_photo(user.id, Some("users/photo.png"))
        .await
        .expect("photo");
    let updated = repository.find_by_id(user.id).await.expect("query").expect("user");
    assert_eq!(updated.photo_path.as_deref(), Some("users/photo.png"));
    repository.update_photo(user.id, None).await.expect("clear photo");

    assert!(!repository.has_associated_records(user.id).await.expect("records"));
    repository.delete(user.id).await.expect("deleted");
    assert!(repository.find_by_id(user.id).await.expect("query").is_none());
}

async fn saved_or_updated(repository: &PostgresUserRepository, user: &User) {
    repository.save(user, false).await.expect("updated");
}

#[laravel::test]
async fn filters_users_with_search_role_active_and_exclusion(_app: Application) {
    let repository = PostgresUserRepository::new();
    let email = format!("{}@example.com", Uuid::new_v4());
    let user = new_user(&email, role_id(), department_id());
    repository.save(&user, true).await.expect("created");

    let (rows, total) = repository
        .find_all_with_filters(Some(&email), Some(role_id()), Some(true), None, 0, 10, "email", "asc")
        .await
        .expect("list");
    assert_eq!(total, 1);
    assert_eq!(rows[0].id, user.id);

    let (rows, total) = repository
        .find_all_with_filters(
            Some(&email),
            Some(role_id()),
            Some(true),
            Some(user.id),
            0,
            10,
            "userName",
            "desc",
        )
        .await
        .expect("excluded");
    assert_eq!(total, 0);
    assert!(rows.is_empty());

    let (_, total) = repository
        .find_all_with_filters(None, None, Some(true), None, 0, 1000, "createdAt", "asc")
        .await
        .expect("all");
    assert!(total >= 2);

    assert!(
        repository
            .find_ids_with_associated_records(&[])
            .await
            .expect("empty")
            .is_empty()
    );
    assert!(
        repository
            .find_ids_with_associated_records(&[admin_id(), operator_id()])
            .await
            .expect("seeded")
            .len()
            <= 2
    );
}
