use uuid::Uuid;

use crate::features::partners::customers::balance::application::dto::response::balance_transaction_response::BalanceTransactionResponse;
use crate::features::partners::customers::balance::application::dto::response::customer_balance_response::CustomerBalanceResponse;
use crate::features::partners::customers::balance::application::mappers::balance_mapper::BalanceMapper;
use crate::features::partners::customers::balance::domain::entity::customer_balance::BalanceError;
use crate::features::partners::customers::balance::domain::repository::customer_balance_repository::CustomerBalanceRepository;
use crate::shared::dto::PageResponse;

pub struct GetCustomerBalanceUseCase<R: CustomerBalanceRepository> {
    repository: R,
}

impl<R: CustomerBalanceRepository> GetCustomerBalanceUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, customer_id: Uuid) -> Result<CustomerBalanceResponse, BalanceError> {
        Ok(self
            .repository
            .find_by_customer_id(customer_id)
            .await?
            .map(|balance| BalanceMapper::to_response(&balance))
            .unwrap_or_else(|| BalanceMapper::to_empty_response(customer_id)))
    }

    pub async fn get_transactions(
        &self,
        customer_id: Uuid,
        page: i64,
        size: i64,
    ) -> Result<PageResponse<BalanceTransactionResponse>, BalanceError> {
        self.get_transactions_filtered(customer_id, page, size, &[]).await
    }

    pub async fn get_transactions_filtered(
        &self,
        customer_id: Uuid,
        page: i64,
        size: i64,
        kinds: &[String],
    ) -> Result<PageResponse<BalanceTransactionResponse>, BalanceError> {
        if page < 0 || size < 1 {
            return Err(BalanceError::Validation(
                "Page must be non-negative and size must be positive".into(),
            ));
        }
        let (transactions, total) = self
            .repository
            .find_transactions_by_customer_id_filtered(customer_id, page, size, kinds)
            .await?;
        let content = transactions
            .iter()
            .map(BalanceMapper::to_transaction_response)
            .collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}
