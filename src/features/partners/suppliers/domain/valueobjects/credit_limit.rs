use laravel::numeric::Decimal;

use super::super::entity::supplier::SupplierError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditLimit(Decimal);

impl CreditLimit {
    pub fn new(value: Decimal) -> Result<Self, SupplierError> {
        if value < Decimal::from(0i64) {
            return Err(SupplierError::Validation(
                "Credit limit must be non-negative".into(),
            ));
        }
        Ok(Self(value))
    }

    pub fn value(&self) -> Decimal {
        self.0.clone()
    }
}
