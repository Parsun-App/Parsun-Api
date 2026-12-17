use std::collections::HashMap;
use uuid::Uuid;

use crate::features::platform::auth::preferences::domain::entity::user_preferences::UserPreferences;

#[allow(async_fn_in_trait)]
pub trait UserPreferencesRepository {
    async fn find_by_user_id(&self, user_id: Uuid) -> laravel::Result<Option<UserPreferences>>;
    async fn save(&self, user_id: Uuid, preferences: &UserPreferences) -> laravel::Result<()>;
    async fn languages_for(&self, user_ids: &[Uuid]) -> laravel::Result<HashMap<Uuid, String>>;
}
