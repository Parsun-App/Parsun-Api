use uuid::Uuid;

use crate::features::portal::application::dto::response::NotificationResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::customer_response_mapper::CustomerResponseMapper;
use crate::features::portal::application::domain::repository::*;

pub struct MarkNotificationReadUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> MarkNotificationReadUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, customer_id: Uuid, notification_id: Uuid) -> Result<NotificationResponse, PortalError> {
        let notification = self
            .repository
            .mark_notification_read(notification_id, customer_id)
            .await?
            .ok_or_else(|| PortalError::Validation(format!("Notification not found: {notification_id}")))?;
        Ok(CustomerResponseMapper::to_notification(&notification))
    }
}
