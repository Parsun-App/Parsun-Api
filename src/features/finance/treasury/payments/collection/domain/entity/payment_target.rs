use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};

#[derive(Debug, Clone)]
pub struct PaymentTarget {
    pub id: Uuid,
    pub payment_id: Uuid,
    pub invoice_id: Uuid,
    pub amount: Decimal,
    pub created_at: String,
}

impl PaymentTarget {
    pub fn create(
        payment_id: Uuid,
        invoice_id: Uuid,
        amount: Decimal,
        now: String,
    ) -> FinanceResult<Self> {
        if amount <= Decimal::from(0) {
            return Err(FinanceError::Validation(
                "Target amount must be greater than zero".into(),
            ));
        }
        Ok(Self {
            id: Uuid::new_v4(),
            payment_id,
            invoice_id,
            amount,
            created_at: now,
        })
    }
}
