use uuid::Uuid;

use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::dto::response::NotificationResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::customer_response_mapper::CustomerResponseMapper;

pub struct ListPortalNotificationsUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> ListPortalNotificationsUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        unread: Option<bool>,
    ) -> Result<Vec<NotificationResponse>, PortalError> {
        let notifications = self.repository.list_notifications(customer_id, unread).await?;
        Ok(notifications
            .iter()
            .map(CustomerResponseMapper::to_notification)
            .collect())
    }
}
