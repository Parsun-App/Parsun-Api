use uuid::Uuid;

use super::get_portal_order_use_case::GetPortalOrderUseCase;
use super::line_support::{portal_order_allocations, zero};
use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::portal_authorization_service::PortalAuthorizationService;
use crate::features::portal::application::dto::response::OrderDetailResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::operations::use_case::order_credit_support::build_order_detail;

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
        if order.status == "CUSTOMER_DRAFT" && order.lines.iter().any(|line| line.allocations.is_empty()) {
            return Err(PortalError::Conflict(
                "Customer draft order requires warehouse stock assignment before confirmation".into(),
            ));
        }
        if order.status != "DRAFT" && order.status != "CUSTOMER_DRAFT" {
            return Err(PortalError::Validation("Only DRAFT orders can be confirmed".into()));
        }
        let credit = self.repository.customer_credit_status(customer_id).await?;
        let shortfall = if order.subtotal > credit.available_credit {
            order.subtotal.clone() - credit.available_credit.clone()
        } else {
            zero()
        };
        if shortfall > zero() {
            let attached = self.repository.order_paid_amount(order.id).await?;
            if attached < shortfall {
                return Err(PortalError::Conflict(format!(
                    "Crédito insuficiente para confirmar el pedido. Faltante: {:.2}. Adjunta un pago por al menos el faltante.",
                    shortfall.to_f64().unwrap_or(0.0)
                )));
            }
        }
        let allocations = portal_order_allocations(&order);
        SalesStockService::consume(
            &allocations,
            "ORDER",
            order.id,
            &order.order_number,
            "Pedido confirmado",
        )
        .await?;
        self.repository.confirm_order(id).await?;
        let persisted = self
            .repository
            .find_order_by_id(id)
            .await?
            .ok_or_else(|| PortalError::NotFound(format!("Order not found with id: {id}")))?;
        let _ = PortalAuthorizationService::require_ownership(customer_id, persisted.customer_id, "Order")?;
        build_order_detail(&self.repository, &persisted).await
    }
}
