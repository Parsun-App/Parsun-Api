use uuid::Uuid;

use crate::features::sales::orders::domain::{
    entity::order::{Order, OrderListFilters, OrderListProjection},
    exceptions::OrderError,
};

#[allow(async_fn_in_trait)]
pub trait OrderRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Order>, OrderError>;
    async fn save(&self, order: &Order) -> Result<Order, OrderError>;
    async fn delete_by_id(&self, id: Uuid) -> Result<(), OrderError>;
    async fn next_sequence_for_year(&self, year: i32) -> Result<i32, OrderError>;
    async fn find_page(
        &self,
        filters: &OrderListFilters,
    ) -> Result<(Vec<OrderListProjection>, i64), OrderError>;
}
