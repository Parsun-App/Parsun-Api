use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::portal::application::exceptions::portal_exception::PortalError;

#[derive(Debug, Clone)]
pub struct PaymentTarget {
    pub id: Uuid,
    pub payment_id: Uuid,
    pub invoice_id: Uuid,
    pub amount: Decimal,
}

impl PaymentTarget {
    pub fn create(payment_id: Uuid, invoice_id: Uuid, amount: Decimal) -> Result<Self, PortalError> {
        if amount <= Decimal::from(0) {
            return Err(PortalError::Validation(
                "Target amount must be greater than zero".into(),
            ));
        }
        Ok(Self {
            id: Uuid::new_v4(),
            payment_id,
            invoice_id,
            amount,
        })
    }
}
