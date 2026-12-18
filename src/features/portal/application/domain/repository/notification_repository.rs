use uuid::Uuid;

use crate::features::portal::application::domain::entity::Notification;
use crate::features::portal::application::exceptions::portal_exception::PortalError;

#[allow(async_fn_in_trait)]
pub trait NotificationRepository {
    async fn list_notifications(
        &self,
        customer_id: Uuid,
        unread: Option<bool>,
    ) -> Result<Vec<Notification>, PortalError>;
    async fn count_unread_notifications(&self, customer_id: Uuid) -> Result<i64, PortalError>;
    async fn mark_notification_read(&self, id: Uuid, customer_id: Uuid) -> Result<Option<Notification>, PortalError>;
    async fn mark_all_notifications_read(&self, customer_id: Uuid) -> Result<(), PortalError>;
}
