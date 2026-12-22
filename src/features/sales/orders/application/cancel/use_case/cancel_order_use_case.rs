use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::sales::orders::application::cancel::request::cancel_order_request::CancelOrderRequest;
use crate::features::sales::orders::application::dto::response::order_detail_response::OrderDetailResponse;
use crate::features::sales::orders::application::mappers::order_mapper::OrderMapper;
use crate::features::sales::orders::domain::{exceptions::OrderError, repository::order_repository::OrderRepository};
use crate::features::sales::shared::stock_allocations::order_allocations;

pub struct CancelOrderUseCase<R: OrderRepository> {
    repository: R,
}

impl<R: OrderRepository> CancelOrderUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid, request: CancelOrderRequest) -> Result<OrderDetailResponse, OrderError> {
        let mut order = self.repository.find_by_id(id).await?.ok_or(OrderError::NotFound(id))?;
        let reason = request
            .reason
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| OrderError::Validation("El motivo de cancelacion es requerido".into()))?;
        let was_draft = order.is_draft();
        let allocations = order_allocations(&order);
        order.cancel(&reason)?;
        if was_draft {
            SalesStockService::release(&allocations).await?;
        } else {
            SalesStockService::restore(
                &allocations,
                "CANCEL_ENTRY",
                "ORDER",
                order.id(),
                order.order_number(),
                "Pedido cancelado",
            )
            .await?;
        }
        let saved = self.repository.save(&order).await?;
        NotificationService::notify_customer(
            saved.customer_id(),
            "ORDER_REJECTED",
            "ORDER",
            saved.id(),
            vec![reason],
        )
        .await?;
        Ok(OrderMapper::to_detail_response(&saved, 0.0, 0.0))
    }
}
