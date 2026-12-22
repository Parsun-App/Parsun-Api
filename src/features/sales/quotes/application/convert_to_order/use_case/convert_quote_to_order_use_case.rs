use laravel::db;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::sales::quotes::application::convert_to_order::response::quote_converted_to_order_response::QuoteConvertedToOrderResponse;
use crate::features::sales::quotes::domain::{exceptions::QuoteError, repository::quote_repository::QuoteRepository};
use crate::features::sales::shared::stock_allocations::quote_allocations;

pub struct ConvertQuoteToOrderUseCase<R: QuoteRepository> {
    repository: R,
}

impl<R: QuoteRepository> ConvertQuoteToOrderUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        quote_id: Uuid,
        authenticated_user_id: Uuid,
    ) -> Result<QuoteConvertedToOrderResponse, QuoteError> {
        let mut quote = self
            .repository
            .find_by_id(quote_id)
            .await?
            .ok_or(QuoteError::NotFound(quote_id))?;
        if quote.status() != "DRAFT" && quote.status() != "CUSTOMER_DRAFT" {
            return Err(QuoteError::State("Only DRAFT quotes can be converted to orders".into()));
        }
        if quote.status() == "CUSTOMER_DRAFT" && quote.lines().iter().any(|line| line.allocations().is_empty()) {
            return Err(QuoteError::State(
                "Customer draft quote requires warehouse stock assignment before conversion".into(),
            ));
        }

        let actor_name: Option<String> =
            db::query!("SELECT first_name || ' ' || last_name FROM users WHERE id = {authenticated_user_id}")
                .scalar::<String>()
                .await?;
        let Some(actor_name) = actor_name else {
            return Err(QuoteError::Validation(format!(
                "User not found: {authenticated_user_id}"
            )));
        };

        let year: Option<i32> = db::query!("SELECT EXTRACT(YEAR FROM CURRENT_DATE)::int AS year")
            .scalar::<i32>()
            .await?;
        let year = year.unwrap_or(0);
        let next: Option<i32> = db::query!(
            "INSERT INTO order_number_sequence (year, next_value)
             VALUES ({year}, 1)
             ON CONFLICT (year) DO UPDATE SET next_value = order_number_sequence.next_value + 1
             RETURNING next_value"
        )
        .insert_returning_as()
        .await?;
        let order_number = format!("ORD-{year}-{:05}", next.unwrap_or(1));
        let allocations = quote_allocations(&quote);
        SalesStockService::reserve(&allocations).await?;
        let order_id = Uuid::new_v4();
        let customer_id = quote.customer_id();
        let customer_name = quote.customer_name().to_owned();
        let customer_rif = quote.customer_rif().to_owned();
        let subtotal = quote.subtotal();
        let status = "DRAFT";

        db::query!(
            "INSERT INTO orders (id, order_number, customer_id, customer_name, customer_rif,
                                 created_by, created_by_name, status, subtotal, created_at, updated_at)
             VALUES ({order_id}, {order_number}, {customer_id}, {customer_name}, {customer_rif},
                     {authenticated_user_id}, {actor_name}, {status}, {subtotal}::numeric,
                     CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
        )
        .insert()
        .await?;

        for line in quote.lines() {
            let order_line_id = Uuid::new_v4();
            let product_id = line.product_id();
            let product_name = line.product_name().to_owned();
            let product_code = line.product_code().to_owned();
            let quantity = line.quantity();
            let unit_price = line.unit_price();
            let line_total = line.line_total();
            let sell_by_lot = line.sell_by_lot();
            let lot_type = line.lot_type().map(str::to_owned);
            let units_per_lot = line.units_per_lot();
            let base_quantity = line.base_quantity();
            db::query!(
                "INSERT INTO order_lines (id, order_id, product_id, product_name, product_code,
                                          quantity, unit_price, line_total, sell_by_lot, lot_type,
                                          units_per_lot, base_quantity)
                 VALUES ({order_line_id}, {order_id}, {product_id}, {product_name}, {product_code},
                         {quantity}::numeric, {unit_price}::numeric, {line_total}::numeric,
                         {sell_by_lot}, {lot_type}, {units_per_lot}, {base_quantity}::numeric)"
            )
            .insert()
            .await?;
            if let Some(category_id) = line.category_id() {
                db::query!(
                    "INSERT INTO order_line_category_snapshots (order_line_id, category_id)
                     VALUES ({order_line_id}, {category_id})"
                )
                .insert()
                .await?;
            }
            for allocation in line.allocations() {
                let allocation_id = Uuid::new_v4();
                let warehouse_id = allocation.warehouse_id();
                let allocated = allocation.allocated_quantity();
                db::query!(
                    "INSERT INTO order_line_allocations (id, order_line_id, warehouse_id, allocated)
                     VALUES ({allocation_id}, {order_line_id}, {warehouse_id}, {allocated}::numeric)"
                )
                .insert()
                .await?;
            }
        }

        let quote_number = quote.quote_number().to_owned();
        quote.mark_converted_to_order(order_id, order_number.clone())?;
        self.repository.save(&quote).await?;
        NotificationService::notify_customer(
            customer_id,
            "QUOTE_CONVERTED_TO_ORDER",
            "QUOTE",
            quote_id,
            vec![order_number.clone()],
        )
        .await?;

        Ok(QuoteConvertedToOrderResponse {
            quote_id,
            quote_number,
            order_id,
            order_number,
        })
    }
}
