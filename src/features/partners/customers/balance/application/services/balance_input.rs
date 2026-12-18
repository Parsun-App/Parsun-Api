use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::partners::customers::balance::domain::entity::customer_balance::BalanceError;

pub fn validate_amount(amount: Option<Decimal>) -> Result<Decimal, BalanceError> {
    let amount = amount.ok_or_else(|| BalanceError::Validation("Amount is required".into()))?;
    if amount <= Decimal::from(0i64) {
        return Err(BalanceError::Validation("Amount must be greater than zero".into()));
    }
    Ok(amount)
}

pub fn require_payment_method(payment_method_id: Option<Uuid>) -> Result<Uuid, BalanceError> {
    payment_method_id.ok_or_else(|| BalanceError::Validation("Payment method is required".into()))
}
