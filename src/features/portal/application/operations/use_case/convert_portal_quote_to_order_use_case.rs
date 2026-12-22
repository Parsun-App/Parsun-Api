use uuid::Uuid;

use super::get_portal_quote_use_case::find_owned_quote;
use super::line_support::{current_year, portal_order_allocations, zero};
use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::portal::application::domain::entity::{Order, OrderLine, OrderLineAllocation};
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::dto::response::QuoteConvertedToOrderResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;

pub struct ConvertPortalQuoteToOrderUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> ConvertPortalQuoteToOrderUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        quote_id: Uuid,
    ) -> Result<QuoteConvertedToOrderResponse, PortalError> {
        let quote = find_owned_quote(&self.repository, customer_id, quote_id).await?;
        if quote.status != "DRAFT" && quote.status != "CUSTOMER_DRAFT" {
            return Err(PortalError::Validation(
                "Only DRAFT quotes can be converted to orders".into(),
            ));
        }
        if quote.status == "CUSTOMER_DRAFT" && quote.lines.iter().any(|line| line.allocations.is_empty()) {
            return Err(PortalError::Conflict(
                "Customer draft quote requires warehouse stock assignment before conversion".into(),
            ));
        }
        let lines: Vec<OrderLine> = quote
            .lines
            .iter()
            .map(|line| OrderLine {
                id: Uuid::new_v4(),
                product_id: line.product_id,
                product_name: line.product_name.clone(),
                product_code: line.product_code.clone(),
                category_id: line.category_id,
                quantity: line.quantity.clone(),
                unit_price: line.unit_price.clone(),
                line_total: line.line_total.clone(),
                sell_by_lot: line.sell_by_lot,
                lot_type: line.lot_type.clone(),
                units_per_lot: line.units_per_lot,
                base_quantity: line.base_quantity.clone(),
                allocations: line
                    .allocations
                    .iter()
                    .map(|allocation| OrderLineAllocation {
                        warehouse_id: allocation.warehouse_id,
                        warehouse_code: None,
                        warehouse_name: Some(allocation.warehouse_name.clone()),
                        allocated: allocation.allocated_quantity.clone(),
                        available: zero(),
                    })
                    .collect(),
            })
            .collect();
        let stock_assigned = !lines.is_empty()
            && lines.iter().all(|line| {
                !line.allocations.is_empty()
                    && line
                        .allocations
                        .iter()
                        .map(|allocation| allocation.allocated.clone())
                        .fold(zero(), |acc, value| acc + value)
                        == line.quantity
            });
        let year = current_year();
        let sequence = self.repository.next_order_number(year).await?;
        let order = Order {
            id: Uuid::new_v4(),
            order_number: format!("ORD-{year}-{sequence:05}"),
            customer_id: quote.customer_id,
            customer_name: quote.customer_name.clone(),
            customer_rif: quote.customer_rif.clone(),
            created_by: None,
            created_by_name: None,
            status: "DRAFT".into(),
            notes: None,
            subtotal: quote.subtotal.clone(),
            invoice_id: None,
            invoice_number: None,
            cancelled_at: None,
            cancelled_reason: None,
            created_at: String::new(),
            updated_at: String::new(),
            stock_assigned,
            line_count: lines.len() as i64,
            lines,
        };
        let allocations = portal_order_allocations(&order);
        SalesStockService::reserve(&allocations).await?;
        if let Err(error) = self.repository.insert_order(&order).await {
            let _ = SalesStockService::release(&allocations).await;
            return Err(error);
        }
        self.repository
            .mark_quote_converted(quote.id, order.id, &order.order_number)
            .await?;
        Ok(QuoteConvertedToOrderResponse {
            quote_id: quote.id,
            quote_number: quote.quote_number,
            order_id: order.id,
            order_number: order.order_number,
        })
    }
}
