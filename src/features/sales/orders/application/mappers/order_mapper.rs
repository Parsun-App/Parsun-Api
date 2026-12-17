use crate::features::sales::orders::application::dto::response::order_detail_response::{
    AllocationDetail, OrderDetailResponse, OrderLineDetailResponse, WarehouseStockDetail,
};
use crate::features::sales::orders::application::dto::response::order_list_response::OrderListResponse;
use crate::features::sales::orders::domain::entity::order::{Order, OrderListProjection};

pub struct OrderMapper;

impl OrderMapper {
    pub fn to_detail_response(order: &Order, credit_limit: f64, available_credit: f64) -> OrderDetailResponse {
        let lines = order
            .lines()
            .iter()
            .map(|line| {
                let allocations = line
                    .allocations()
                    .iter()
                    .map(|allocation| AllocationDetail {
                        warehouse_id: allocation.warehouse_id(),
                        warehouse_code: allocation.warehouse_code().map(str::to_owned),
                        warehouse_name: allocation.warehouse_name().map(str::to_owned),
                        allocated: allocation.allocated(),
                        available_stock: allocation.available_stock(),
                    })
                    .collect();
                let stocks = line
                    .warehouse_stocks()
                    .iter()
                    .map(|stock| WarehouseStockDetail {
                        warehouse_id: stock.warehouse_id,
                        warehouse_code: stock.warehouse_code.clone(),
                        warehouse_name: stock.warehouse_name.clone(),
                        quantity: stock.quantity,
                        reserved: stock.reserved,
                        available: stock.available,
                    })
                    .collect();
                OrderLineDetailResponse {
                    id: line.id(),
                    product_id: line.product_id(),
                    product_name: line.product_name().to_owned(),
                    product_code: line.product_code().to_owned(),
                    quantity: line.quantity(),
                    unit_price: line.unit_price(),
                    line_total: line.line_total(),
                    sell_by_lot: line.sell_by_lot(),
                    lot_type: line.lot_type().map(str::to_owned),
                    units_per_lot: line.units_per_lot(),
                    base_quantity: line.base_quantity(),
                    warehouse_allocations: allocations,
                    warehouse_stocks: stocks,
                }
            })
            .collect();

        OrderDetailResponse {
            id: order.id(),
            order_number: order.order_number().to_owned(),
            customer_id: order.customer_id(),
            customer_name: order.customer_name().to_owned(),
            customer_rif: order.customer_rif().to_owned(),
            created_by: order.created_by(),
            created_by_name: order.created_by_name().map(str::to_owned),
            status: order.status().to_owned(),
            notes: order.notes().map(str::to_owned),
            subtotal: order.subtotal(),
            invoice_id: order.invoice_id(),
            invoice_number: order.invoice_number().map(str::to_owned),
            cancelled_at: order.cancelled_at().map(str::to_owned),
            cancelled_reason: order.cancelled_reason().map(str::to_owned),
            created_at: order.created_at().to_owned(),
            updated_at: order.updated_at().to_owned(),
            lines,
            credit_limit,
            available_credit,
        }
    }

    pub fn to_list_response(projection: &OrderListProjection) -> OrderListResponse {
        OrderListResponse {
            id: projection.id,
            order_number: projection.order_number.clone(),
            customer_id: projection.customer_id,
            customer_name: projection.customer_name.clone(),
            status: projection.status.clone(),
            subtotal: projection.subtotal,
            line_count: projection.line_count,
            invoice_id: projection.invoice_id,
            created_at: projection.created_at.clone(),
            stock_assigned: projection.stock_assigned,
        }
    }
}
