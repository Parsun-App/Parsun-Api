use crate::features::portal::application::domain::entity::Order;
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::dto::response::OrderDetailResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::money;
use crate::features::portal::application::mappers::order_response_mapper::{OrderCreditInfo, OrderResponseMapper};

pub async fn build_order_detail<R: PortalRepository>(
    repository: &R,
    order: &Order,
) -> Result<OrderDetailResponse, PortalError> {
    let status = repository.customer_credit_status(order.customer_id).await?;
    let attached_payment_amount = repository.order_paid_amount(order.id).await?;
    let credit = OrderCreditInfo {
        credit_limit: money(&status.credit_limit),
        available_credit: money(&status.available_credit),
        balance_in_favor: money(&status.balance_in_favor),
        current_debt: money(&status.current_debt),
        pending_orders_amount: money(&status.pending_orders_amount),
        attached_payment_amount: money(&attached_payment_amount),
    };
    Ok(OrderResponseMapper::to_detail_response(order, Some(&credit)))
}
