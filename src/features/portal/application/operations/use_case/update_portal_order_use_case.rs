use uuid::Uuid;

use super::get_portal_order_use_case::GetPortalOrderUseCase;
use super::line_support::{build_order_lines, validate_notes, zero};
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::dto::request::UpdatePortalOrderRequest;
use crate::features::portal::application::dto::response::OrderDetailResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::money;
use crate::features::portal::application::mappers::order_response_mapper::OrderResponseMapper;

pub struct UpdatePortalOrderUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> UpdatePortalOrderUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        id: Uuid,
        request: UpdatePortalOrderRequest,
    ) -> Result<OrderDetailResponse, PortalError> {
        let get_order = GetPortalOrderUseCase::new(&self.repository);
        let mut order = get_order.find_owned(customer_id, id).await?;
        if order.status != "DRAFT" && order.status != "CUSTOMER_DRAFT" {
            return Err(PortalError::Validation(
                "Only DRAFT or CUSTOMER_DRAFT orders can be updated".into(),
            ));
        }
        validate_notes(request.notes.as_deref())?;
        let raw_lines = request
            .lines
            .unwrap_or_default()
            .into_iter()
            .map(|line| (line.product_id, line.quantity, line.unit_price))
            .collect();
        let lines = build_order_lines(&self.repository, customer_id, raw_lines).await?;
        let subtotal = lines
            .iter()
            .map(|line| line.line_total.clone())
            .fold(zero(), |acc, value| acc + value);
        order.notes = request.notes;
        order.line_count = lines.len() as i64;
        order.lines = lines;
        order.subtotal = subtotal;
        self.repository.update_order_header(&order).await?;
        self.repository.replace_order_lines(&order).await?;
        let persisted = self
            .repository
            .find_order_by_id(id)
            .await?
            .ok_or_else(|| PortalError::NotFound(format!("Order not found with id: {id}")))?;
        let (credit_limit, available_credit) = self.repository.customer_credit(customer_id).await?;
        Ok(OrderResponseMapper::to_detail_response(
            &persisted,
            Some(money(&credit_limit)),
            Some(money(&available_credit)),
        ))
    }
}
