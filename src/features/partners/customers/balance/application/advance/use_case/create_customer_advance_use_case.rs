use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::partners::customers::balance::application::add::use_case::add_to_customer_balance_use_case::AddToCustomerBalanceUseCase;
use crate::features::partners::customers::balance::application::dto::response::customer_balance_response::CustomerBalanceResponse;
use crate::features::partners::customers::balance::domain::entity::customer_balance::BalanceError;
use crate::features::partners::customers::balance::domain::repository::customer_balance_repository::CustomerBalanceRepository;
use crate::features::partners::customers::balance::domain::valueobjects::balance_type::BalanceType;

pub struct CreateCustomerAdvanceUseCase<R: CustomerBalanceRepository> {
    add_to_balance: AddToCustomerBalanceUseCase<R>,
}

impl<R: CustomerBalanceRepository> CreateCustomerAdvanceUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self {
            add_to_balance: AddToCustomerBalanceUseCase::new(repository),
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
            _ => "Anticipo de cliente".to_owned(),
        };
        let mutation = self
            .add_to_balance
            .execute_with_transaction(
                customer_id,
                BalanceType::Advanced,
                amount,
                BalanceType::Advanced,
                None,
                Some(description),
                None,
                user_id,
            )
            .await?;
        Ok(mutation.balance)
    }
}
