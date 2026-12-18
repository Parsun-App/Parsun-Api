use uuid::Uuid;

use super::postgres_portal_repository::PostgresPortalRepository;
use crate::features::portal::application::domain::entity::Notification;
use crate::features::portal::application::domain::repository::NotificationRepository;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::infrastructure::persistence::repositories::notification_queries;

impl NotificationRepository for PostgresPortalRepository {
    async fn list_notifications(
        &self,
        customer_id: Uuid,
        unread: Option<bool>,
    ) -> Result<Vec<Notification>, PortalError> {
        notification_queries::list_notifications(customer_id, unread).await
    }

    async fn count_unread_notifications(&self, customer_id: Uuid) -> Result<i64, PortalError> {
        notification_queries::count_unread_notifications(customer_id).await
    }

    async fn mark_notification_read(&self, id: Uuid, customer_id: Uuid) -> Result<Option<Notification>, PortalError> {
        notification_queries::mark_notification_read(id, customer_id).await
    }

    async fn mark_all_notifications_read(&self, customer_id: Uuid) -> Result<(), PortalError> {
        notification_queries::mark_all_notifications_read(customer_id).await
    }
}
