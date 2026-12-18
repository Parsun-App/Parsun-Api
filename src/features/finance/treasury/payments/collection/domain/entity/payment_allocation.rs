use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};

#[derive(Debug, Clone)]
pub struct PaymentAllocation {
    pub id: Uuid,
    pub payment_id: Uuid,
    pub invoice_id: Uuid,
    pub allocated_amount: Decimal,
    pub created_at: String,
}

impl PaymentAllocation {
    pub fn create(payment_id: Uuid, invoice_id: Uuid, allocated_amount: Decimal, now: String) -> FinanceResult<Self> {
        if allocated_amount <= Decimal::from(0) {
            return Err(FinanceError::Validation(
                "Allocated amount must be greater than zero".into(),
            ));
        }
        Ok(Self {
            id: Uuid::new_v4(),
            payment_id,
            invoice_id,
            allocated_amount,
            created_at: now,
        })
    }
}
