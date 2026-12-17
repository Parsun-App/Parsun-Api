use std::collections::HashMap;
use std::sync::Mutex;

use app::features::platform::auth::preferences::application::services::user_preferences_service::{current, update};
use app::features::platform::auth::preferences::domain::entity::user_preferences::UserPreferences;
use app::features::platform::auth::preferences::domain::repository::user_preferences_repository::UserPreferencesRepository;
use uuid::Uuid;

#[derive(Default)]
struct FakePreferencesRepository {
    stored: Mutex<HashMap<Uuid, UserPreferences>>,
}

impl UserPreferencesRepository for FakePreferencesRepository {
    async fn find_by_user_id(&self, user_id: Uuid) -> laravel::Result<Option<UserPreferences>> {
        Ok(self.stored.lock().expect("lock").get(&user_id).cloned())
    }

    async fn save(&self, user_id: Uuid, preferences: &UserPreferences) -> laravel::Result<()> {
        self.stored.lock().expect("lock").insert(user_id, preferences.clone());
        Ok(())
    }

    async fn languages_for(&self, user_ids: &[Uuid]) -> laravel::Result<HashMap<Uuid, String>> {
        let stored = self.stored.lock().expect("lock");
        Ok(user_ids
            .iter()
            .filter_map(|id| stored.get(id).map(|prefs| (*id, prefs.language.clone())))
            .collect())
    }
}

#[tokio::test]
async fn current_returns_defaults_when_user_has_no_preferences() {
    let repository = FakePreferencesRepository::default();
    let preferences = current(&repository, Uuid::new_v4()).await.expect("current");

    assert_eq!(preferences, UserPreferences::defaults());
}

#[tokio::test]
async fn update_saves_preferences_and_applies_language() {
    let repository = FakePreferencesRepository::default();
    let user_id = Uuid::new_v4();
    let requested = UserPreferences::new("dark", "informative", true, false, Some("es")).expect("valid");

    let updated = update(&repository, user_id, requested, Some("en".into()))
        .await
        .expect("updated");

    assert_eq!(updated.language, "en");
    assert_eq!(updated.theme_mode, "dark");
    let stored = current(&repository, user_id).await.expect("stored");
    assert_eq!(stored, updated);
}

#[tokio::test]
async fn update_preserves_current_language_when_not_provided() {
    let repository = FakePreferencesRepository::default();
    let user_id = Uuid::new_v4();
    let initial = UserPreferences::new("light", "minimal", false, true, Some("en")).expect("valid");
    repository.save(user_id, &initial).await.expect("seed");

    let requested = UserPreferences::new("system", "minimal", true, true, Some("en")).expect("valid");
    let updated = update(&repository, user_id, requested, None).await.expect("updated");

    assert_eq!(updated.language, "en");
    assert_eq!(updated.theme_mode, "system");
    assert!(updated.shortcuts_enabled);
}

#[tokio::test]
async fn update_rejects_unsupported_language() {
    let repository = FakePreferencesRepository::default();
    let user_id = Uuid::new_v4();
    let requested = UserPreferences::defaults();

    let error = update(&repository, user_id, requested, Some("fr".into()))
        .await
        .expect_err("unsupported");
    assert!(current(&repository, user_id).await.expect("current") == UserPreferences::defaults());
    assert!(!error.to_string().is_empty());
}
