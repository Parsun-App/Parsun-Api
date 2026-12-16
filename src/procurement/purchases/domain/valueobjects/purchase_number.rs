use super::super::exceptions::PurchaseError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseNumber(String);

impl PurchaseNumber {
    pub fn new(value: impl Into<String>) -> Result<Self, PurchaseError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(PurchaseError::Validation(
                "PurchaseNumber cannot be blank".into(),
            ));
        }
        Ok(Self(value))
    }

    pub fn reconstitute(value: String) -> Self {
        Self(value)
    }

    pub fn of(year: i32, sequence: i32) -> Result<Self, PurchaseError> {
        if sequence <= 0 {
            return Err(PurchaseError::Validation(
                "Sequence must be greater than zero".into(),
            ));
        }
        Ok(Self(format!("PUR-{year}-{sequence:05}")))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}
