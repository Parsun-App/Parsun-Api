use crate::features::portal::application::dto::response::{
    PortalQuoteDetailResponse, PortalQuoteItemResponse, PortalQuoteListResponse,
};
use crate::features::portal::application::mappers::money;
use crate::features::portal::application::domain::entity::Quote;

pub struct PortalQuoteMapper;

impl PortalQuoteMapper {
    pub fn to_list_response(quote: &Quote) -> PortalQuoteListResponse {
        PortalQuoteListResponse {
            id: quote.id,
            number: quote.quote_number.clone(),
            quote_number: quote.quote_number.clone(),
            date: quote.expiry_date.clone(),
            expiry_date: quote.expiry_date.clone(),
            status: quote.status.clone(),
            total: money(&quote.subtotal),
            subtotal: money(&quote.subtotal),
            items: quote.lines.len() as i64,
            created_at: Some(quote.created_at.clone()),
        }
    }

    pub fn to_detail_response(quote: &Quote) -> PortalQuoteDetailResponse {
        let items: Vec<PortalQuoteItemResponse> = quote
            .lines
            .iter()
            .map(|line| PortalQuoteItemResponse {
                product_id: line.product_id,
                product_code: line.product_code.clone(),
                product_name: line.product_name.clone(),
                quantity: money(&line.quantity),
                unit_price: money(&line.unit_price),
                total: money(&line.line_total),
            })
            .collect();
        PortalQuoteDetailResponse {
            id: quote.id,
            number: quote.quote_number.clone(),
            quote_number: quote.quote_number.clone(),
            date: quote.expiry_date.clone(),
            status: quote.status.clone(),
            total: money(&quote.subtotal),
            subtotal: money(&quote.subtotal),
            notes: quote.notes.clone(),
            expiry_date: quote.expiry_date.clone(),
            order_number: quote.order_number.clone(),
            created_by_name: quote.created_by_name.clone(),
            created_at: Some(quote.created_at.clone()),
            lines: items.clone(),
            items,
        }
    }
}
