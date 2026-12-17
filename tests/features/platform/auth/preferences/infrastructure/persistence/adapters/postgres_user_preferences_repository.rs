use app::features::platform::auth::preferences::domain::entity::user_preferences::UserPreferences;
use app::features::platform::auth::preferences::domain::repository::user_preferences_repository::UserPreferencesRepository;
use app::features::platform::auth::preferences::infrastructure::persistence::adapters::postgres_user_preferences_repository::PostgresUserPreferencesRepository;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_id, operator_id};

#[laravel::test]
async fn saves_reads_and_updates_preferences(_app: Application) {
    let repository = PostgresUserPreferencesRepository::new();
    let user_id = operator_id();

    assert!(repository.find_by_user_id(user_id).await.expect("query").is_none());

    let preferences = UserPreferences::new("dark", "informative", true, false, Some("en")).expect("valid");
    repository.save(user_id, &preferences).await.expect("saved");

    let stored = repository
        .find_by_user_id(user_id)
        .await
        .expect("query")
        .expect("persisted");
    assert_eq!(stored, preferences);

    let updated = UserPreferences::new("light", "minimal", false, true, Some("es")).expect("valid");
    repository.save(user_id, &updated).await.expect("updated");
    let stored = repository
        .find_by_user_id(user_id)
        .await
        .expect("query")
        .expect("persisted");
    assert_eq!(stored, updated);
}

#[laravel::test]
async fn languages_for_returns_only_existing_preferences(_app: Application) {
    let repository = PostgresUserPreferencesRepository::new();
    let missing_id = Uuid::new_v4();

    let preferences = UserPreferences::new("system", "minimal", false, true, Some("en")).expect("valid");
    repository.save(operator_id(), &preferences).await.expect("saved");

    assert!(repository.languages_for(&[]).await.expect("empty").is_empty());

    let languages = repository
        .languages_for(&[admin_id(), operator_id(), missing_id])
        .await
        .expect("languages");
    assert_eq!(languages.get(&operator_id()).map(String::as_str), Some("en"));
    assert!(!languages.contains_key(&missing_id));
}
