use uuid::Uuid;

use crate::features::partners::customers::balance::domain::entity::balance_transaction::BalanceTransaction;
use crate::features::partners::customers::balance::domain::entity::customer_balance::{BalanceError, CustomerBalance};

#[allow(async_fn_in_trait)]
pub trait CustomerBalanceRepository {
    async fn save(&self, balance: &CustomerBalance) -> Result<CustomerBalance, BalanceError>;
    async fn find_by_customer_id(&self, customer_id: Uuid) -> Result<Option<CustomerBalance>, BalanceError>;
    async fn save_transaction(&self, transaction: &BalanceTransaction) -> Result<BalanceTransaction, BalanceError>;
    async fn find_transactions_by_customer_id(
        &self,
        customer_id: Uuid,
        page: i64,
        size: i64,
    ) -> Result<(Vec<BalanceTransaction>, i64), BalanceError>;
    async fn find_transactions_by_customer_id_filtered(
        &self,
        customer_id: Uuid,
        page: i64,
        size: i64,
        kinds: &[String],
    ) -> Result<(Vec<BalanceTransaction>, i64), BalanceError> {
        let _ = kinds;
        self.find_transactions_by_customer_id(customer_id, page, size).await
    }
}
