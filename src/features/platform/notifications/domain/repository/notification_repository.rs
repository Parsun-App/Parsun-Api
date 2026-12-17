use uuid::Uuid;

use crate::features::platform::notifications::domain::entity::notification::Notification;

#[allow(async_fn_in_trait)]
pub trait NotificationRepository {
    async fn find_by_user_id(&self, user_id: Uuid) -> laravel::Result<Vec<Notification>>;
    async fn find_by_id(&self, id: Uuid) -> laravel::Result<Option<Notification>>;
    async fn count_unread_by_user_id(&self, user_id: Uuid) -> laravel::Result<i64>;
    async fn mark_as_read(&self, id: Uuid) -> laravel::Result<()>;
    async fn mark_all_as_read_by_user_id(&self, user_id: Uuid) -> laravel::Result<()>;
    async fn notify_admins(
        &self,
        kind: &str,
        title: &str,
        message: &str,
        reference_type: &str,
        reference_id: Uuid,
    ) -> laravel::Result<()>;
}
