use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::partners::customers::balance::application::dto::response::customer_balance_mutation_response::CustomerBalanceMutationResponse;
use crate::features::partners::customers::balance::application::dto::response::customer_balance_response::CustomerBalanceResponse;
use crate::features::partners::customers::balance::application::mappers::balance_mapper::BalanceMapper;
use crate::features::partners::customers::balance::domain::entity::balance_transaction::BalanceTransaction;
use crate::features::partners::customers::balance::domain::entity::customer_balance::BalanceError;
use crate::features::partners::customers::balance::domain::repository::customer_balance_repository::CustomerBalanceRepository;
use crate::features::partners::customers::balance::domain::valueobjects::balance_type::BalanceType;

pub struct ConsumeCustomerBalanceUseCase<R: CustomerBalanceRepository> {
    repository: R,
}

impl<R: CustomerBalanceRepository> ConsumeCustomerBalanceUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        kind: BalanceType,
        amount: Decimal,
        reference_type: BalanceType,
        reference_id: Option<Uuid>,
        number: Option<String>,
        reference_number: Option<String>,
        created_by: Uuid,
    ) -> Result<CustomerBalanceResponse, BalanceError> {
        let result = self
            .execute_with_transaction(
                customer_id,
                kind,
                amount,
                reference_type,
                reference_id,
                number,
                reference_number,
                created_by,
            )
            .await?;
        Ok(result.balance)
    }

    pub async fn execute_with_transaction(
        &self,
        customer_id: Uuid,
        kind: BalanceType,
        amount: Decimal,
        reference_type: BalanceType,
        reference_id: Option<Uuid>,
        number: Option<String>,
        reference_number: Option<String>,
        created_by: Uuid,
    ) -> Result<CustomerBalanceMutationResponse, BalanceError> {
        let mut balance = self
            .repository
            .find_by_customer_id(customer_id)
            .await?
            .ok_or(BalanceError::NotFound(customer_id))?;
        balance.consume_from_balance(&amount)?;
        let negative_amount = Decimal::from(0i64) - amount;
        let transaction = BalanceTransaction::create(
            customer_id,
            kind,
            negative_amount,
            reference_type,
            reference_id,
            number,
            reference_number,
            created_by,
        );
        let saved_balance = self.repository.save(&balance).await?;
        let saved_transaction = self.repository.save_transaction(&transaction).await?;
        Ok(CustomerBalanceMutationResponse {
            balance: BalanceMapper::to_response(&saved_balance),
            transaction_id: saved_transaction.id,
        })
    }
}
