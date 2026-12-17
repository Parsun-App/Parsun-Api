use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::partners::customers::balance::application::consume::use_case::consume_customer_balance_use_case::ConsumeCustomerBalanceUseCase;
use crate::features::partners::customers::balance::application::dto::response::customer_balance_response::CustomerBalanceResponse;
use crate::features::partners::customers::balance::domain::entity::customer_balance::BalanceError;
use crate::features::partners::customers::balance::domain::repository::customer_balance_repository::CustomerBalanceRepository;
use crate::features::partners::customers::balance::domain::valueobjects::balance_type::BalanceType;

pub struct RefundCustomerBalanceUseCase<R: CustomerBalanceRepository> {
    consume_balance: ConsumeCustomerBalanceUseCase<R>,
}

impl<R: CustomerBalanceRepository> RefundCustomerBalanceUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self {
            consume_balance: ConsumeCustomerBalanceUseCase::new(repository),
        }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        amount: Decimal,
        _payment_method_id: Option<Uuid>,
        notes: Option<String>,
        user_id: Uuid,
    ) -> Result<CustomerBalanceResponse, BalanceError> {
        let description = match notes {
            Some(value) if !value.trim().is_empty() => value,
            _ => "Devolución de saldo a favor".to_owned(),
        };
        let mutation = self
            .consume_balance
            .execute_with_transaction(
                customer_id,
                BalanceType::Refund,
                amount,
                BalanceType::Refund,
                None,
                Some(description),
                None,
                user_id,
            )
            .await?;
        Ok(mutation.balance)
    }
}
