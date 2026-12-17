use laravel::db;
use uuid::Uuid;

use crate::features::sales::orders::application::dto::response::order_detail_response::OrderDetailResponse;
use crate::features::sales::orders::application::mappers::order_mapper::OrderMapper;
use crate::features::sales::orders::domain::{
    exceptions::OrderError, repository::order_repository::OrderRepository,
};

pub struct GetOrderByIdUseCase<R: OrderRepository> {
    repository: R,
}

impl<R: OrderRepository> GetOrderByIdUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<OrderDetailResponse, OrderError> {
        let order = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(OrderError::NotFound(id))?;

        let customer_id = order.customer_id();
        let credit_limit: Option<f64> = db::query!(
            "SELECT credit_limit::float8 AS credit_limit FROM customers WHERE id = {customer_id}"
        )
        .scalar::<f64>()
        .await
        .ok()
        .flatten();
        let credit_limit = credit_limit.unwrap_or(0.0);
        let available_credit = credit_limit;
        Ok(OrderMapper::to_detail_response(&order, credit_limit, available_credit))
    }
}
