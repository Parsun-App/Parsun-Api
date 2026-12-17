use crate::features::portal::application::dto::response::{
    PortalOrderDetailResponse, PortalOrderItemResponse, PortalOrderListResponse,
};
use crate::features::portal::application::mappers::money;
use crate::features::portal::application::domain::entity::Order;

pub struct PortalOrderMapper;

impl PortalOrderMapper {
    pub fn to_list_response(order: &Order) -> PortalOrderListResponse {
        PortalOrderListResponse {
            id: order.id,
            number: order.order_number.clone(),
            order_number: order.order_number.clone(),
            date: Some(order.created_at.clone()),
            status: order.status.clone(),
            total: money(&order.subtotal),
            subtotal: money(&order.subtotal),
            items: order.line_count,
            line_count: order.line_count,
            created_at: Some(order.created_at.clone()),
        }
    }

    pub fn to_detail_response(order: &Order) -> PortalOrderDetailResponse {
        let items: Vec<PortalOrderItemResponse> = order
            .lines
            .iter()
            .map(|line| PortalOrderItemResponse {
                product_id: line.product_id,
                product_code: line.product_code.clone(),
                product_name: line.product_name.clone(),
                quantity: money(&line.quantity),
                unit_price: money(&line.unit_price),
                total: money(&line.line_total),
            })
            .collect();
        PortalOrderDetailResponse {
            id: order.id,
            number: order.order_number.clone(),
            order_number: order.order_number.clone(),
            date: Some(order.created_at.clone()),
            status: order.status.clone(),
            total: money(&order.subtotal),
            subtotal: money(&order.subtotal),
            notes: order.notes.clone(),
            created_by_name: order.created_by_name.clone(),
            created_at: Some(order.created_at.clone()),
            invoice_number: order.invoice_number.clone(),
            lines: items.clone(),
            items,
        }
    }
}
