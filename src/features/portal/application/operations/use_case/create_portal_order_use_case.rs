use uuid::Uuid;

use super::line_support::{build_order_lines, current_year, portal_order_allocations, validate_notes};
use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::portal::application::domain::entity::Order;
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::portal::application::dto::request::CreatePortalOrderRequest;
use crate::features::portal::application::dto::response::OrderDetailResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::operations::use_case::order_credit_support::build_order_detail;

pub struct CreatePortalOrderUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> CreatePortalOrderUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        request: CreatePortalOrderRequest,
    ) -> Result<OrderDetailResponse, PortalError> {
        validate_notes(request.notes.as_deref())?;
        let raw_lines = request
            .lines
            .unwrap_or_default()
            .into_iter()
            .map(|line| (line.product_id, line.quantity, line.unit_price))
            .collect();
        let lines = build_order_lines(&self.repository, customer_id, raw_lines).await?;
        let customer = self
            .repository
            .find_customer_auth_by_id(customer_id)
            .await?
            .ok_or_else(|| PortalError::Validation(format!("Customer not found: {customer_id}")))?;
        let subtotal = lines.iter().map(|line| line.line_total.clone()).fold(
            crate::features::portal::application::operations::use_case::line_support::zero(),
            |acc, value| acc + value,
        );
        let year = current_year();
        let sequence = self.repository.next_order_number(year).await?;
        let order = Order {
            id: Uuid::new_v4(),
            order_number: format!("ORD-{year}-{sequence:05}"),
            customer_id,
            customer_name: customer.legal_name.clone(),
            customer_rif: customer.rif,
            created_by: Some(customer_id),
            created_by_name: Some(customer.legal_name),
            status: "CUSTOMER_DRAFT".into(),
            notes: request.notes,
            subtotal,
            invoice_id: None,
            invoice_number: None,
            cancelled_at: None,
            cancelled_reason: None,
            created_at: String::new(),
            updated_at: String::new(),
            stock_assigned: false,
            line_count: lines.len() as i64,
            lines,
        };
        let allocations = portal_order_allocations(&order);
        SalesStockService::reserve(&allocations).await?;
        if let Err(error) = self.repository.insert_order(&order).await {
            let _ = SalesStockService::release(&allocations).await;
            return Err(error);
        }
        let (kind, title, message) = NotificationService::order_created();
        NotificationService::notify_admins(kind, title, message, "ORDER", order.id).await?;
        let persisted = self
            .repository
            .find_order_by_id(order.id)
            .await?
            .ok_or_else(|| PortalError::NotFound(format!("Order not found with id: {}", order.id)))?;
        build_order_detail(&self.repository, &persisted).await
    }
}
