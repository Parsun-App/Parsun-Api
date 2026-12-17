use crate::features::sales::quotes::application::dto::response::{
    quote_allocation_detail_response::QuoteAllocationDetailResponse,
    quote_detail_response::QuoteDetailResponse,
    quote_line_detail_response::QuoteLineDetailResponse,
    quote_list_response::QuoteListResponse,
    warehouse_stock_info_response::WarehouseStockInfoResponse,
};
use crate::features::sales::quotes::domain::entity::quote::{Quote, QuoteListProjection};

pub struct QuoteMapper;

impl QuoteMapper {
    pub fn to_detail_response(quote: &Quote) -> QuoteDetailResponse {
        let lines = quote
            .lines()
            .iter()
            .map(|line| {
                let allocations = line
                    .allocations()
                    .iter()
                    .map(|allocation| QuoteAllocationDetailResponse {
                        id: allocation.id(),
                        warehouse_id: allocation.warehouse_id(),
                        warehouse_name: allocation.warehouse_name().to_owned(),
                        allocated_quantity: allocation.allocated_quantity(),
                    })
                    .collect();
                let stocks = line
                    .warehouse_stocks()
                    .iter()
                    .map(|stock| WarehouseStockInfoResponse {
                        warehouse_id: stock.warehouse_id,
                        warehouse_name: stock.warehouse_name.clone(),
                        available: stock.available,
                    })
                    .collect();
                QuoteLineDetailResponse {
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
                    allocations,
                    warehouse_stocks: stocks,
                }
            })
            .collect();

        QuoteDetailResponse {
            id: quote.id(),
            quote_number: quote.quote_number().to_owned(),
            customer_id: quote.customer_id(),
            customer_name: quote.customer_name().to_owned(),
            customer_rif: quote.customer_rif().to_owned(),
            created_by: quote.created_by(),
            created_by_name: quote.created_by_name().map(str::to_owned),
            status: quote.status().to_owned(),
            expiry_date: quote.expiry_date().map(str::to_owned),
            notes: quote.notes().map(str::to_owned),
            subtotal: quote.subtotal(),
            order_id: quote.order_id(),
            order_number: quote.order_number().map(str::to_owned),
            invoice_id: quote.invoice_id(),
            invoice_number: quote.invoice_number().map(str::to_owned),
            cancelled_at: quote.cancelled_at().map(str::to_owned),
            cancelled_reason: quote.cancelled_reason().map(str::to_owned),
            created_at: quote.created_at().to_owned(),
            updated_at: quote.updated_at().to_owned(),
            lines,
        }
    }

    pub fn to_list_response(projection: &QuoteListProjection) -> QuoteListResponse {
        QuoteListResponse {
            id: projection.id,
            quote_number: projection.quote_number.clone(),
            customer_id: projection.customer_id,
            customer_name: projection.customer_name.clone(),
            customer_rif: projection.customer_rif.clone(),
            status: projection.status.clone(),
            expiry_date: projection.expiry_date.clone(),
            subtotal: projection.subtotal,
            created_by: projection.created_by,
            created_by_name: projection.created_by_name.clone(),
            created_at: projection.created_at.clone(),
            updated_at: projection.updated_at.clone(),
            stock_assigned: projection.stock_assigned,
        }
    }
}
