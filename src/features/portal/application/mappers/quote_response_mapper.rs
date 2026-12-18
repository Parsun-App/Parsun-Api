use crate::features::portal::application::domain::entity::Quote;
use crate::features::portal::application::dto::response::{
    QuoteAllocationDetailResponse, QuoteDetailResponse, QuoteLineDetailResponse, QuoteListResponse,
    WarehouseStockInfoResponse,
};
use crate::features::portal::application::mappers::money;

pub struct QuoteResponseMapper;

impl QuoteResponseMapper {
    pub fn to_list_response(quote: &Quote) -> QuoteListResponse {
        QuoteListResponse {
            id: quote.id,
            quote_number: quote.quote_number.clone(),
            customer_id: quote.customer_id,
            customer_name: quote.customer_name.clone(),
            customer_rif: quote.customer_rif.clone(),
            status: quote.status.clone(),
            expiry_date: quote.expiry_date.clone(),
            subtotal: money(&quote.subtotal),
            created_by: quote.created_by,
            created_by_name: quote.created_by_name.clone(),
            created_at: Some(quote.created_at.clone()),
            updated_at: Some(quote.updated_at.clone()),
            stock_assigned: quote.stock_assigned,
        }
    }

    pub fn to_detail_response(quote: &Quote) -> QuoteDetailResponse {
        let lines = quote
            .lines
            .iter()
            .map(|line| QuoteLineDetailResponse {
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
                allocations: line
                    .allocations
                    .iter()
                    .map(|allocation| QuoteAllocationDetailResponse {
                        id: allocation.id,
                        warehouse_id: allocation.warehouse_id,
                        warehouse_name: allocation.warehouse_name.clone(),
                        allocated_quantity: money(&allocation.allocated_quantity),
                    })
                    .collect(),
                warehouse_stocks: line
                    .warehouse_stocks
                    .iter()
                    .map(|stock| WarehouseStockInfoResponse {
                        warehouse_id: stock.warehouse_id,
                        warehouse_name: stock.warehouse_name.clone(),
                        available: money(&stock.available),
                    })
                    .collect(),
            })
            .collect();
        QuoteDetailResponse {
            id: quote.id,
            quote_number: quote.quote_number.clone(),
            customer_id: quote.customer_id,
            customer_name: quote.customer_name.clone(),
            customer_rif: quote.customer_rif.clone(),
            created_by: quote.created_by,
            created_by_name: quote.created_by_name.clone(),
            status: quote.status.clone(),
            expiry_date: quote.expiry_date.clone(),
            notes: quote.notes.clone(),
            subtotal: money(&quote.subtotal),
            order_id: quote.order_id,
            order_number: quote.order_number.clone(),
            invoice_id: quote.invoice_id,
            invoice_number: quote.invoice_number.clone(),
            cancelled_at: quote.cancelled_at.clone(),
            cancelled_reason: quote.cancelled_reason.clone(),
            created_at: Some(quote.created_at.clone()),
            updated_at: Some(quote.updated_at.clone()),
            lines,
        }
    }
}
