use std::collections::HashMap;

use laravel::db;
use uuid::Uuid;

use crate::features::platform::notifications::domain::entity::notification_preferences::NotificationPreferences;
use crate::features::platform::notifications::domain::repository::notification_preferences_repository::NotificationPreferencesRepository;

#[derive(Debug, Clone, Default)]
pub struct PostgresNotificationPreferencesRepository;

impl PostgresNotificationPreferencesRepository {
    pub fn new() -> Self {
        Self
    }
}

impl NotificationPreferencesRepository for PostgresNotificationPreferencesRepository {
    async fn find(&self, user_id: Uuid) -> laravel::Result<Option<NotificationPreferences>> {
        let enabled: Option<bool> =
            db::query!("SELECT enabled FROM notification_preferences WHERE user_id = {user_id}")
                .scalar::<bool>()
                .await?;
        let Some(enabled) = enabled else {
            return Ok(None);
        };

        #[derive(Debug, db::FromRow)]
        struct ModuleRow {
            module: String,
            enabled: bool,
        }
        let rows: Vec<ModuleRow> =
            db::query!("SELECT module, enabled FROM notification_module_preferences WHERE user_id = {user_id}")
                .select_as()
                .await?;
        let modules: HashMap<String, bool> = rows.into_iter().map(|row| (row.module, row.enabled)).collect();
        Ok(Some(NotificationPreferences { enabled, modules }))
    }

    async fn save(&self, user_id: Uuid, preferences: &NotificationPreferences) -> laravel::Result<()> {
        let enabled = preferences.enabled;
        db::query!(
            "INSERT INTO notification_preferences (user_id, enabled, updated_at)
             VALUES ({user_id}, {enabled}, CURRENT_TIMESTAMP)
             ON CONFLICT (user_id) DO UPDATE SET enabled = EXCLUDED.enabled, updated_at = CURRENT_TIMESTAMP"
        )
        .insert()
        .await?;
        for (module, module_enabled) in &preferences.modules {
            let module = module.clone();
            let module_enabled = *module_enabled;
            db::query!(
                "INSERT INTO notification_module_preferences (user_id, module, enabled, updated_at)
                 VALUES ({user_id}, {module}, {module_enabled}, CURRENT_TIMESTAMP)
                 ON CONFLICT (user_id, module) DO UPDATE SET enabled = EXCLUDED.enabled, updated_at = CURRENT_TIMESTAMP"
            )
            .insert()
            .await?;
        }
        Ok(())
    }
}
