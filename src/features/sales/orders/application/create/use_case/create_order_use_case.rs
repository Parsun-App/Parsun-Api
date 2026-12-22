use laravel::db;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::sales::orders::application::create::request::create_order_request::CreateOrderRequest;
use crate::features::sales::orders::application::dto::response::order_detail_response::OrderDetailResponse;
use crate::features::sales::orders::application::mappers::order_mapper::OrderMapper;
use crate::features::sales::shared::stock_allocations::order_allocations;
use crate::features::sales::orders::domain::{
    entity::{order::Order, order_line::OrderLine, order_line_allocation::OrderLineAllocation},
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

pub struct CreateOrderUseCase<R: OrderRepository> {
    repository: R,
}

impl<R: OrderRepository> CreateOrderUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        request: CreateOrderRequest,
        authenticated_user_id: Uuid,
    ) -> Result<OrderDetailResponse, OrderError> {
        let customer_id = request
            .customer_id
            .ok_or_else(|| OrderError::Validation("Customer is required".into()))?;

        let customer: Option<(String, String)> =
            db::query!("SELECT legal_name, rif FROM customers WHERE id = {customer_id}")
                .select_one_as()
                .await?;
        let Some((customer_name, customer_rif)) = customer else {
            return Err(OrderError::Validation(format!("Customer not found: {customer_id}")));
        };

        let actor_name: Option<String> =
            db::query!("SELECT first_name || ' ' || last_name FROM users WHERE id = {authenticated_user_id}")
                .scalar::<String>()
                .await?;
        let Some(actor_name) = actor_name else {
            return Err(OrderError::Validation(format!(
                "User not found: {authenticated_user_id}"
            )));
        };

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
                    let warehouse_id = allocation.warehouse_id.unwrap_or_else(Uuid::nil);
                    let allocated = allocation.allocated.unwrap_or(0.0);
                    OrderLineAllocation::create(warehouse_id, allocated)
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

        let year = SqlYear::current().await?;
        let sequence = self.repository.next_sequence_for_year(year).await?;
        let order_number = format!("ORD-{year}-{sequence:05}");

        let order = Order::create(
            order_number,
            customer_id,
            customer_name,
            customer_rif,
            Some(authenticated_user_id),
            Some(actor_name),
            request.notes,
            lines,
        )?;
        let allocations = order_allocations(&order);
        SalesStockService::reserve(&allocations).await?;
        let saved = match self.repository.save(&order).await {
            Ok(saved) => saved,
            Err(error) => {
                let _ = SalesStockService::release(&allocations).await;
                return Err(error);
            }
        };
        Ok(OrderMapper::to_detail_response(&saved, 0.0, 0.0))
    }
}

pub struct SqlYear;

impl SqlYear {
    pub async fn current() -> Result<i32, OrderError> {
        let year: Option<i32> = db::query!("SELECT EXTRACT(YEAR FROM CURRENT_DATE)::int AS year")
            .scalar::<i32>()
            .await?;
        Ok(year.unwrap_or(0))
    }
}
