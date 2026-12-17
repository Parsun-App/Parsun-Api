use crate::features::procurement::purchases::returns::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseReturnNumber(String);

impl PurchaseReturnNumber {
    pub fn new(value: impl Into<String>) -> Result<Self, PurchaseReturnError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(PurchaseReturnError::Validation(
                "PurchaseReturnNumber cannot be blank".into(),
            ));
        }
        Ok(Self(value))
    }

    pub fn reconstitute(value: String) -> Self {
        Self(value)
    }

    pub fn of(year: i32, sequence: i32) -> Result<Self, PurchaseReturnError> {
        if sequence <= 0 {
            return Err(PurchaseReturnError::Validation(
                "Sequence must be greater than zero".into(),
            ));
        }
        Ok(Self(format!("PRET-{year}-{sequence:04}")))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}
