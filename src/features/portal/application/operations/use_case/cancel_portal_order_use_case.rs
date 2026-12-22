use uuid::Uuid;

use super::get_portal_order_use_case::GetPortalOrderUseCase;
use super::line_support::portal_order_allocations;
use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::portal::application::dto::request::CancelPortalOrderRequest;
use crate::features::portal::application::dto::response::OrderDetailResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::operations::use_case::order_credit_support::build_order_detail;

pub struct CancelPortalOrderUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> CancelPortalOrderUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        id: Uuid,
        request: CancelPortalOrderRequest,
    ) -> Result<OrderDetailResponse, PortalError> {
        let get_order = GetPortalOrderUseCase::new(&self.repository);
        let order = get_order.find_owned(customer_id, id).await?;
        let reason = request
            .reason
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| PortalError::Validation("Cancellation reason is required".into()))?;
        if reason.chars().count() > 500 {
            return Err(PortalError::Validation("Reason must be at most 500 characters".into()));
        }
        if !matches!(order.status.as_str(), "DRAFT" | "CUSTOMER_DRAFT" | "CONFIRMED") {
            return Err(PortalError::Validation(format!(
                "Only DRAFT or CONFIRMED orders can be cancelled, current: {}",
                order.status
            )));
        }
        let was_draft = matches!(order.status.as_str(), "DRAFT" | "CUSTOMER_DRAFT");
        let allocations = portal_order_allocations(&order);
        if was_draft {
            SalesStockService::release(&allocations).await?;
        } else {
            SalesStockService::restore(
                &allocations,
                "CANCEL_ENTRY",
                "ORDER",
                order.id,
                &order.order_number,
                "Pedido cancelado",
            )
            .await?;
        }
        self.repository.cancel_order(id, &reason).await?;
        let persisted = self
            .repository
            .find_order_by_id(id)
            .await?
            .ok_or_else(|| PortalError::NotFound(format!("Order not found with id: {id}")))?;
        let (kind, title_key, message_key) = NotificationService::order_cancelled();
        NotificationService::notify_admins_with_keys(
            kind,
            title_key,
            message_key,
            vec![
                persisted.customer_name.clone(),
                persisted.order_number.clone(),
                reason,
            ],
            "ORDER",
            persisted.id,
        )
        .await?;
        build_order_detail(&self.repository, &persisted).await
    }
}
