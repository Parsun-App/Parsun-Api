use uuid::Uuid;

use crate::features::sales::orders::domain::{
    exceptions::OrderError, repository::order_repository::OrderRepository,
};

pub struct DeleteOrderUseCase<R: OrderRepository> {
    repository: R,
}

impl<R: OrderRepository> DeleteOrderUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<(), OrderError> {
        let order = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(OrderError::NotFound(id))?;
        order.ensure_deletable()?;
        self.repository.delete_by_id(id).await
    }
}
