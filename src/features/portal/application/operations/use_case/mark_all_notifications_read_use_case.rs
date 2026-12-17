use uuid::Uuid;

use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::domain::repository::*;

pub struct MarkAllNotificationsReadUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> MarkAllNotificationsReadUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, customer_id: Uuid) -> Result<(), PortalError> {
        self.repository.mark_all_notifications_read(customer_id).await
    }
}
