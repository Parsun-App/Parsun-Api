use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::sales::orders::domain::{exceptions::OrderError, repository::order_repository::OrderRepository};
use crate::features::sales::shared::stock_allocations::order_allocations;

pub struct DeleteOrderUseCase<R: OrderRepository> {
    repository: R,
}

impl<R: OrderRepository> DeleteOrderUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<(), OrderError> {
        let order = self.repository.find_by_id(id).await?.ok_or(OrderError::NotFound(id))?;
        order.ensure_deletable()?;
        let allocations = order_allocations(&order);
        SalesStockService::release(&allocations).await?;
        self.repository.delete_by_id(id).await
    }
}
