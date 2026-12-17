use laravel::db;
use uuid::Uuid;

use crate::features::sales::quotes::application::create::request::create_quote_request::CreateQuoteRequest;
use crate::features::sales::quotes::application::dto::response::quote_detail_response::QuoteDetailResponse;
use crate::features::sales::quotes::application::mappers::quote_mapper::QuoteMapper;
use crate::features::sales::quotes::domain::{
    entity::{quote::Quote, quote_allocation::QuoteAllocation, quote_line::QuoteLine},
    exceptions::QuoteError,
    repository::quote_repository::QuoteRepository,
};

#[derive(Debug, db::FromRow)]
pub struct QuoteProductRow {
    pub name: String,
    pub code: String,
    pub category_id: Uuid,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
}

pub struct CreateQuoteUseCase<R: QuoteRepository> {
    repository: R,
}

impl<R: QuoteRepository> CreateQuoteUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        request: CreateQuoteRequest,
        authenticated_user_id: Uuid,
    ) -> Result<QuoteDetailResponse, QuoteError> {
        let customer_id = request
            .customer_id
            .ok_or_else(|| QuoteError::Validation("Customer is required".into()))?;
        let customer: Option<(String, String)> =
            db::query!("SELECT legal_name, rif FROM customers WHERE id = {customer_id}")
                .select_one_as()
                .await?;
        let Some((customer_name, customer_rif)) = customer else {
            return Err(QuoteError::Validation(format!("Customer not found: {customer_id}")));
        };
        let actor_name: Option<String> = db::query!(
            "SELECT first_name || ' ' || last_name FROM users WHERE id = {authenticated_user_id}"
        )
        .scalar::<String>()
        .await?;
        let created_by_name = actor_name.unwrap_or_else(|| customer_name.clone());

        let mut lines = Vec::new();
        for line_request in request.lines.unwrap_or_default() {
            let product_id = line_request
                .product_id
                .ok_or_else(|| QuoteError::Validation("Product is required".into()))?;
            let quantity = line_request
                .quantity
                .ok_or_else(|| QuoteError::Validation("Quantity is required".into()))?;
            let unit_price = line_request
                .unit_price
                .ok_or_else(|| QuoteError::Validation("Unit price is required".into()))?;
            if quantity <= 0.0 {
                return Err(QuoteError::Validation("Quantity must be greater than zero".into()));
            }
            if unit_price <= 0.0 {
                return Err(QuoteError::Validation("Unit price must be greater than zero".into()));
            }
            let product: Option<QuoteProductRow> = db::query!(
                "SELECT name, code, category_id, sell_by_lot, lot_type, units_per_lot
                 FROM products WHERE id = {product_id}"
            )
            .select_one_as()
            .await?;
            let Some(product) = product else {
                return Err(QuoteError::Validation(format!("Product not found: {product_id}")));
            };
            let mut line = QuoteLine::create(
                product_id,
                product.name,
                product.code.clone(),
                Some(product.category_id),
                quantity,
                unit_price,
            );
            let base_quantity = if product.sell_by_lot {
                match product.units_per_lot {
                    Some(units) => quantity * units as f64,
                    None => quantity,
                }
            } else {
                quantity
            };
            line.apply_lot(
                product.sell_by_lot,
                product.lot_type,
                product.units_per_lot,
                base_quantity,
            );

            let allocations = line_request.warehouse_allocations.unwrap_or_default();
            if allocations.is_empty() {
                return Err(QuoteError::Validation(format!(
                    "At least one warehouse allocation is required for product {}",
                    product.code
                )));
            }
            let mut allocated_total = 0.0;
            for allocation_request in allocations {
                let warehouse_id = allocation_request
                    .warehouse_id
                    .ok_or_else(|| QuoteError::Validation("Warehouse is required".into()))?;
                let allocated_quantity = allocation_request
                    .allocated_quantity
                    .ok_or_else(|| QuoteError::Validation("Allocated quantity is required".into()))?;
                if allocated_quantity <= 0.0 {
                    return Err(QuoteError::Validation(
                        "Allocated quantity must be greater than zero".into(),
                    ));
                }
                let warehouse_name: Option<String> = db::query!(
                    "SELECT name FROM warehouses WHERE id = {warehouse_id}"
                )
                .scalar::<String>()
                .await?;
                let Some(warehouse_name) = warehouse_name else {
                    return Err(QuoteError::Validation(format!(
                        "Warehouse not found: {warehouse_id}"
                    )));
                };
                line.add_allocation(QuoteAllocation::create(
                    product_id,
                    warehouse_id,
                    warehouse_name,
                    allocated_quantity,
                ));
                allocated_total += allocated_quantity;
            }
            if (allocated_total - quantity).abs() > 1e-9 {
                return Err(QuoteError::Validation(format!(
                    "Allocated quantity must equal line quantity for product {}",
                    product_id
                )));
            }
            lines.push(line);
        }

        let year: Option<i32> = db::query!("SELECT EXTRACT(YEAR FROM CURRENT_DATE)::int AS year")
            .scalar::<i32>()
            .await?;
        let year = year.unwrap_or(0);
        let sequence = self.repository.next_sequence_for_year(year).await?;
        if sequence > 9999 {
            return Err(QuoteError::Validation("Sequence must be at most 9999".into()));
        }
        let quote_number = format!("PRE-{year}-{sequence:04}");
        let quote = Quote::create(
            quote_number,
            customer_id,
            customer_name,
            customer_rif,
            Some(authenticated_user_id),
            Some(created_by_name),
            request.expiry_date,
            request.notes,
            lines,
        )?;
        let saved = self.repository.save(&quote).await?;
        Ok(QuoteMapper::to_detail_response(&saved))
    }
}
