use uuid::Uuid;

use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::exceptions::portal_exception::PortalError;

pub struct UnreadNotificationsCountUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> UnreadNotificationsCountUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, customer_id: Uuid) -> Result<i64, PortalError> {
        self.repository.count_unread_notifications(customer_id).await
    }
}
