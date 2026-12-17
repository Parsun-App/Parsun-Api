use crate::shared::infrastructure::numeric::decimal_json;
use crate::features::partners::customers::balance::application::dto::response::balance_transaction_response::BalanceTransactionResponse;
use crate::features::partners::customers::balance::application::dto::response::customer_balance_response::CustomerBalanceResponse;
use crate::features::partners::customers::balance::domain::entity::balance_transaction::BalanceTransaction;
use crate::features::partners::customers::balance::domain::entity::customer_balance::CustomerBalance;
use uuid::Uuid;

pub struct BalanceMapper;

impl BalanceMapper {
    pub fn to_response(balance: &CustomerBalance) -> CustomerBalanceResponse {
        CustomerBalanceResponse {
            customer_id: balance.customer_id,
            total_balance: decimal_json(&balance.total_balance),
            created_at: balance.created_at.clone(),
            updated_at: balance.updated_at.clone(),
        }
    }

    pub fn to_transaction_response(transaction: &BalanceTransaction) -> BalanceTransactionResponse {
        BalanceTransactionResponse {
            id: transaction.id,
            customer_id: transaction.customer_id,
            kind: transaction.kind.as_str().to_owned(),
            amount: decimal_json(&transaction.amount),
            reference_type: transaction.reference_type.as_str().to_owned(),
            reference_id: transaction.reference_id,
            number: transaction.number.clone(),
            reference_number: transaction.reference_number.clone(),
            created_by: transaction.created_by,
            created_at: transaction.created_at.clone(),
        }
    }

    pub fn to_empty_response(customer_id: Uuid) -> CustomerBalanceResponse {
        CustomerBalanceResponse {
            customer_id,
            total_balance: decimal_json(&laravel::numeric::Decimal::from(0i64)),
            created_at: None,
            updated_at: None,
        }
    }
}
