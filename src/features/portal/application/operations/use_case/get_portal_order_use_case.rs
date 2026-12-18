use uuid::Uuid;

use crate::features::portal::application::domain::entity::Order;
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::portal_authorization_service::PortalAuthorizationService;
use crate::features::portal::application::dto::response::OrderDetailResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::money;
use crate::features::portal::application::mappers::order_response_mapper::OrderResponseMapper;

pub struct GetPortalOrderUseCase<'a, R: PortalRepository> {
    repository: &'a R,
}

impl<'a, R: PortalRepository> GetPortalOrderUseCase<'a, R> {
    pub fn new(repository: &'a R) -> Self {
        Self { repository }
    }

    pub async fn find_owned(&self, customer_id: Uuid, id: Uuid) -> Result<Order, PortalError> {
        let order = self
            .repository
            .find_order_by_id(id)
            .await?
            .ok_or_else(|| PortalError::NotFound(format!("Order not found with id: {id}")))?;
        PortalAuthorizationService::require_ownership(customer_id, order.customer_id, "Order")?;
        Ok(order)
    }

    pub async fn execute(&self, customer_id: Uuid, id: Uuid) -> Result<OrderDetailResponse, PortalError> {
        let order = self.find_owned(customer_id, id).await?;
        let (credit_limit, available_credit) = self.repository.customer_credit(customer_id).await?;
        Ok(OrderResponseMapper::to_detail_response(
            &order,
            Some(money(&credit_limit)),
            Some(money(&available_credit)),
        ))
    }
}
