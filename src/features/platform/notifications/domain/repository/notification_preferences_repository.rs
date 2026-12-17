use uuid::Uuid;

use crate::features::platform::notifications::domain::entity::notification_preferences::NotificationPreferences;

#[allow(async_fn_in_trait)]
pub trait NotificationPreferencesRepository {
    async fn find(&self, user_id: Uuid) -> laravel::Result<Option<NotificationPreferences>>;
    async fn save(&self, user_id: Uuid, preferences: &NotificationPreferences) -> laravel::Result<()>;
}
