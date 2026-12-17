use crate::features::portal::application::dto::response::{
    OrderAllocationDetail, OrderDetailResponse, OrderLineDetailResponse, OrderListResponse,
    OrderWarehouseStockDetail,
};
use crate::features::portal::application::mappers::money;
use crate::features::portal::application::domain::entity::Order;

pub struct OrderResponseMapper;

impl OrderResponseMapper {
    pub fn to_list_response(order: &Order) -> OrderListResponse {
        OrderListResponse {
            id: order.id,
            order_number: order.order_number.clone(),
            customer_id: order.customer_id,
            customer_name: order.customer_name.clone(),
            status: order.status.clone(),
            subtotal: money(&order.subtotal),
            line_count: order.line_count,
            invoice_id: order.invoice_id,
            created_at: Some(order.created_at.clone()),
            stock_assigned: order.stock_assigned,
        }
    }

    pub fn to_detail_response(
        order: &Order,
        credit_limit: Option<f64>,
        available_credit: Option<f64>,
    ) -> OrderDetailResponse {
        let lines = order
            .lines
            .iter()
            .map(|line| OrderLineDetailResponse {
                id: line.id,
                product_id: line.product_id,
                product_name: line.product_name.clone(),
                product_code: line.product_code.clone(),
                quantity: money(&line.quantity),
                unit_price: money(&line.unit_price),
                line_total: money(&line.line_total),
                sell_by_lot: line.sell_by_lot,
                lot_type: line.lot_type.clone(),
                units_per_lot: line.units_per_lot,
                base_quantity: money(&line.base_quantity),
                warehouse_allocations: line
                    .allocations
                    .iter()
                    .map(|allocation| OrderAllocationDetail {
                        warehouse_id: allocation.warehouse_id,
                        warehouse_code: allocation.warehouse_code.clone(),
                        warehouse_name: allocation.warehouse_name.clone(),
                        allocated: money(&allocation.allocated),
                        available_stock: money(&allocation.available),
                    })
                    .collect(),
                warehouse_stocks: Vec::<OrderWarehouseStockDetail>::new(),
            })
            .collect();
        OrderDetailResponse {
            id: order.id,
            order_number: order.order_number.clone(),
            customer_id: order.customer_id,
            customer_name: order.customer_name.clone(),
            customer_rif: order.customer_rif.clone(),
            created_by: order.created_by,
            created_by_name: order.created_by_name.clone(),
            status: order.status.clone(),
            notes: order.notes.clone(),
            subtotal: money(&order.subtotal),
            invoice_id: order.invoice_id,
            invoice_number: order.invoice_number.clone(),
            cancelled_at: order.cancelled_at.clone(),
            cancelled_reason: order.cancelled_reason.clone(),
            created_at: Some(order.created_at.clone()),
            updated_at: Some(order.updated_at.clone()),
            lines,
            credit_limit,
            available_credit,
        }
    }
}
