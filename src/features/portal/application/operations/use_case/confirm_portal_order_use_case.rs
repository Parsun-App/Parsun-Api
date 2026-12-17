use uuid::Uuid;

use super::get_portal_order_use_case::GetPortalOrderUseCase;
use crate::features::portal::application::dto::response::OrderDetailResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::order_response_mapper::OrderResponseMapper;
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::portal_authorization_service::PortalAuthorizationService;

pub struct ConfirmPortalOrderUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> ConfirmPortalOrderUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, customer_id: Uuid, id: Uuid) -> Result<OrderDetailResponse, PortalError> {
        let get_order = GetPortalOrderUseCase::new(&self.repository);
        let order = get_order.find_owned(customer_id, id).await?;
        if order.status == "CUSTOMER_DRAFT"
            && order.lines.iter().any(|line| line.allocations.is_empty())
        {
            return Err(PortalError::Conflict(
                "Customer draft order requires warehouse stock assignment before confirmation".into(),
            ));
        }
        if order.status != "DRAFT" && order.status != "CUSTOMER_DRAFT" {
            return Err(PortalError::Validation(
                "Only DRAFT orders can be confirmed".into(),
            ));
        }
        self.repository.confirm_order(id).await?;
        let persisted = self
            .repository
            .find_order_by_id(id)
            .await?
            .ok_or_else(|| PortalError::NotFound(format!("Order not found with id: {id}")))?;
        let _ = PortalAuthorizationService::require_ownership(customer_id, persisted.customer_id, "Order")?;
        Ok(OrderResponseMapper::to_detail_response(&persisted, None, None))
    }
}
