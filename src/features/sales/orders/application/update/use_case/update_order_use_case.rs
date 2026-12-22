use laravel::db;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::sales::orders::application::dto::response::order_detail_response::OrderDetailResponse;
use crate::features::sales::shared::stock_allocations::order_allocations;
use crate::features::sales::orders::application::mappers::order_mapper::OrderMapper;
use crate::features::sales::orders::application::update::request::update_order_request::UpdateOrderRequest;
use crate::features::sales::orders::domain::{
    entity::{order_line::OrderLine, order_line_allocation::OrderLineAllocation},
    exceptions::OrderError,
    repository::order_repository::OrderRepository,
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

pub struct UpdateOrderUseCase<R: OrderRepository> {
    repository: R,
}

impl<R: OrderRepository> UpdateOrderUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid, request: UpdateOrderRequest) -> Result<OrderDetailResponse, OrderError> {
        let mut order = self.repository.find_by_id(id).await?.ok_or(OrderError::NotFound(id))?;

        let line_requests = request.lines.unwrap_or_default();
        let mut lines = Vec::with_capacity(line_requests.len());
        for line_request in line_requests {
            let product_id = line_request
                .product_id
                .ok_or_else(|| OrderError::Validation("Product is required".into()))?;
            let quantity = line_request
                .quantity
                .ok_or_else(|| OrderError::Validation("Quantity is required".into()))?;
            let unit_price = line_request
                .unit_price
                .ok_or_else(|| OrderError::Validation("Unit price is required".into()))?;
            if quantity <= 0.0 {
                return Err(OrderError::Validation("Quantity must be greater than zero".into()));
            }
            if unit_price < 0.0 {
                return Err(OrderError::Validation(
                    "Unit price must be greater than or equal to zero".into(),
                ));
            }
            let product: Option<ProductRow> = db::query!(
                "SELECT name, code, category_id, sell_by_lot, lot_type, units_per_lot
                 FROM products WHERE id = {product_id}"
            )
            .select_one_as()
            .await?;
            let Some(product) = product else {
                return Err(OrderError::Validation(format!("Product not found: {product_id}")));
            };
            let allocations = line_request
                .warehouse_allocations
                .unwrap_or_default()
                .into_iter()
                .map(|allocation| {
                    OrderLineAllocation::create(
                        allocation.warehouse_id.unwrap_or_else(Uuid::nil),
                        allocation.allocated.unwrap_or(0.0),
                    )
                })
                .collect();
            let base_quantity = if product.sell_by_lot {
                match product.units_per_lot {
                    Some(units) => quantity * units as f64,
                    None => quantity,
                }
            } else {
                quantity
            };
            lines.push(OrderLine::create(
                product_id,
                product.name,
                product.code,
                Some(product.category_id),
                quantity,
                unit_price,
                product.sell_by_lot,
                product.lot_type,
                product.units_per_lot,
                base_quantity,
                allocations,
            ));
        }

        let previous_allocations = order_allocations(&order);
        order.update(request.notes, lines)?;
        let next_allocations = order_allocations(&order);
        SalesStockService::replace_reservation(&previous_allocations, &next_allocations).await?;
        let saved = match self.repository.save(&order).await {
            Ok(saved) => saved,
            Err(error) => {
                let _ = SalesStockService::replace_reservation(&next_allocations, &previous_allocations).await;
                return Err(error);
            }
        };
        Ok(OrderMapper::to_detail_response(&saved, 0.0, 0.0))
    }
}
