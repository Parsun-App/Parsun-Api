use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::partners::customers::balance::application::add::use_case::add_to_customer_balance_use_case::AddToCustomerBalanceUseCase;
use crate::features::partners::customers::balance::application::dto::response::customer_balance_response::CustomerBalanceResponse;
use crate::features::partners::customers::balance::domain::entity::customer_balance::BalanceError;
use crate::features::partners::customers::balance::domain::repository::customer_balance_repository::CustomerBalanceRepository;
use crate::features::partners::customers::balance::domain::valueobjects::balance_type::BalanceType;

pub struct CreateManualBalanceUseCase<R: CustomerBalanceRepository> {
    add_to_balance: AddToCustomerBalanceUseCase<R>,
}

impl<R: CustomerBalanceRepository> CreateManualBalanceUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self {
            add_to_balance: AddToCustomerBalanceUseCase::new(repository),
        }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        amount: Decimal,
        notes: Option<String>,
        reference: Option<String>,
        user_id: Uuid,
    ) -> Result<CustomerBalanceResponse, BalanceError> {
        let notes = notes
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| BalanceError::Validation("Notes are required".into()))?;
        if notes.chars().count() > 100 {
            return Err(BalanceError::Validation("Notes cannot exceed 100 characters".into()));
        }
        let reference = reference
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        if reference.as_ref().is_some_and(|value| value.chars().count() > 100) {
            return Err(BalanceError::Validation(
                "Reference cannot exceed 100 characters".into(),
            ));
        }
        let mutation = self
            .add_to_balance
            .execute_with_transaction(
                customer_id,
                BalanceType::Manual,
                amount,
                BalanceType::Manual,
                None,
                Some(notes),
                reference,
                user_id,
            )
            .await?;
        Ok(mutation.balance)
    }
}
