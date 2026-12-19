use uuid::Uuid;

use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::sales::orders::application::dto::response::order_detail_response::OrderDetailResponse;
use crate::features::sales::orders::application::mappers::order_mapper::OrderMapper;
use crate::features::sales::orders::domain::{exceptions::OrderError, repository::order_repository::OrderRepository};

pub struct ConfirmOrderUseCase<R: OrderRepository> {
    repository: R,
}

impl<R: OrderRepository> ConfirmOrderUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<OrderDetailResponse, OrderError> {
        let mut order = self.repository.find_by_id(id).await?.ok_or(OrderError::NotFound(id))?;
        order.confirm()?;
        let saved = self.repository.save(&order).await?;
        NotificationService::notify_customer(saved.customer_id(), "ORDER_APPROVED", "ORDER", saved.id(), vec![])
            .await?;
        Ok(OrderMapper::to_detail_response(&saved, 0.0, 0.0))
    }
}
