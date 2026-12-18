use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};

#[derive(Debug, Clone)]
pub struct SupplierPaymentAllocation {
    pub id: Uuid,
    pub payment_id: Uuid,
    pub purchase_id: Uuid,
    pub allocated_amount: Decimal,
    pub created_at: String,
}

impl SupplierPaymentAllocation {
    pub fn create(payment_id: Uuid, purchase_id: Uuid, allocated_amount: Decimal, now: String) -> FinanceResult<Self> {
        if allocated_amount <= Decimal::from(0) {
            return Err(FinanceError::Validation(
                "Allocated amount must be greater than zero".into(),
            ));
        }
        Ok(Self {
            id: Uuid::new_v4(),
            payment_id,
            purchase_id,
            allocated_amount,
            created_at: now,
        })
    }
}
