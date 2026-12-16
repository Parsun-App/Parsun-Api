use super::super::entity::supplier::SupplierError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreditDays(i32);

impl CreditDays {
    pub fn new(value: i32) -> Result<Self, SupplierError> {
        if !(0..=365).contains(&value) {
            return Err(SupplierError::Validation(
                "Credit days must be between 0 and 365".into(),
            ));
        }
        Ok(Self(value))
    }

    pub fn value(&self) -> i32 {
        self.0
    }
}
