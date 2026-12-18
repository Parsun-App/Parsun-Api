use std::collections::HashMap;

use laravel::db;
use uuid::Uuid;

use crate::features::platform::auth::preferences::domain::entity::user_preferences::UserPreferences;
use crate::features::platform::auth::preferences::domain::repository::user_preferences_repository::UserPreferencesRepository;

#[derive(Debug, db::FromRow)]
struct PreferencesRow {
    theme_mode: String,
    color_mode: String,
    shortcuts_enabled: bool,
    show_shortcut_hints: bool,
    language: String,
}

#[derive(Debug, Clone, Default)]
pub struct PostgresUserPreferencesRepository;

impl PostgresUserPreferencesRepository {
    pub fn new() -> Self {
        Self
    }
}

impl UserPreferencesRepository for PostgresUserPreferencesRepository {
    async fn find_by_user_id(&self, user_id: Uuid) -> laravel::Result<Option<UserPreferences>> {
        let row: Option<PreferencesRow> = db::query!(
            "SELECT theme_mode, color_mode, shortcuts_enabled, show_shortcut_hints, language
             FROM auth_user_preferences WHERE user_id = {user_id}"
        )
        .select_one_as()
        .await?;
        Ok(row.map(|row| UserPreferences {
            theme_mode: row.theme_mode,
            color_mode: row.color_mode,
            shortcuts_enabled: row.shortcuts_enabled,
            show_shortcut_hints: row.show_shortcut_hints,
            language: row.language,
        }))
    }

    async fn save(&self, user_id: Uuid, preferences: &UserPreferences) -> laravel::Result<()> {
        let theme_mode = preferences.theme_mode.clone();
        let color_mode = preferences.color_mode.clone();
        let shortcuts_enabled = preferences.shortcuts_enabled;
        let show_shortcut_hints = preferences.show_shortcut_hints;
        let language = preferences.language.clone();
        db::query!(
            "INSERT INTO auth_user_preferences
                (user_id, theme_mode, color_mode, shortcuts_enabled, show_shortcut_hints, language)
             VALUES ({user_id}, {theme_mode}, {color_mode}, {shortcuts_enabled}, {show_shortcut_hints}, {language})
             ON CONFLICT (user_id) DO UPDATE SET
                theme_mode = EXCLUDED.theme_mode,
                color_mode = EXCLUDED.color_mode,
                shortcuts_enabled = EXCLUDED.shortcuts_enabled,
                show_shortcut_hints = EXCLUDED.show_shortcut_hints,
                language = EXCLUDED.language"
        )
        .insert()
        .await?;
        Ok(())
    }

    async fn languages_for(&self, user_ids: &[Uuid]) -> laravel::Result<HashMap<Uuid, String>> {
        if user_ids.is_empty() {
            return Ok(HashMap::new());
        }
        #[derive(Debug, db::FromRow)]
        struct LanguageRow {
            user_id: Uuid,
            language: String,
        }
        let ids = user_ids.to_vec();
        let rows: Vec<LanguageRow> =
            db::query!("SELECT user_id, language FROM auth_user_preferences WHERE user_id IN ({...ids})")
                .select_as()
                .await?;
        Ok(rows.into_iter().map(|row| (row.user_id, row.language)).collect())
    }
}
