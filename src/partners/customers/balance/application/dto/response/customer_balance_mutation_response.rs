use uuid::Uuid;

use super::customer_balance_response::CustomerBalanceResponse;

#[derive(Debug, Clone)]
pub struct CustomerBalanceMutationResponse {
    pub balance: CustomerBalanceResponse,
    pub transaction_id: Uuid,
}
