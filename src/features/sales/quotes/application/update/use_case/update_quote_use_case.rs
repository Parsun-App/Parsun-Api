use laravel::db;
use uuid::Uuid;

use crate::features::sales::quotes::application::create::request::create_quote_request::QuoteLineRequest;
use crate::features::sales::quotes::application::dto::response::quote_detail_response::QuoteDetailResponse;
use crate::features::sales::quotes::application::mappers::quote_mapper::QuoteMapper;
use crate::features::sales::quotes::application::update::request::update_quote_request::UpdateQuoteRequest;
use crate::features::sales::quotes::domain::{
    entity::{quote_allocation::QuoteAllocation, quote_line::QuoteLine},
    exceptions::QuoteError,
    repository::quote_repository::QuoteRepository,
};

#[derive(Debug, db::FromRow)]
struct ProductRow {
    name: String,
    code: String,
    category_id: Uuid,
    sell_by_lot: bool,
    lot_type: Option<String>,
    units_per_lot: Option<i32>,
}

pub struct UpdateQuoteUseCase<R: QuoteRepository> {
    repository: R,
}

impl<R: QuoteRepository> UpdateQuoteUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        request: UpdateQuoteRequest,
    ) -> Result<QuoteDetailResponse, QuoteError> {
        let mut quote = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(QuoteError::NotFound(id))?;
        if !quote.can_be_modified() {
            return Err(QuoteError::State(
                "Quote can only be modified in DRAFT status".into(),
            ));
        }
        let lines = self.build_lines(request.lines.unwrap_or_default()).await?;
        quote.replace_lines(lines)?;
        let saved = self.repository.save(&quote).await?;
        Ok(QuoteMapper::to_detail_response(&saved))
    }

    async fn build_lines(&self, requests: Vec<QuoteLineRequest>) -> Result<Vec<QuoteLine>, QuoteError> {
        let mut lines = Vec::new();
        for line_request in requests {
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
            let product: Option<ProductRow> = db::query!(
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
                product.code,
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
            for allocation_request in line_request.warehouse_allocations.unwrap_or_default() {
                let warehouse_id = allocation_request
                    .warehouse_id
                    .ok_or_else(|| QuoteError::Validation("Warehouse is required".into()))?;
                let allocated_quantity = allocation_request
                    .allocated_quantity
                    .unwrap_or(0.0);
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
            }
            lines.push(line);
        }
        Ok(lines)
    }
}
