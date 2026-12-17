use super::super::entity::supplier::SupplierError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupplierAlias(String);

impl SupplierAlias {
    pub fn new(value: &str) -> Result<Self, SupplierError> {
        if value.trim().is_empty() {
            return Err(SupplierError::Validation(
                "Supplier alias cannot be null or blank".into(),
            ));
        }
        let trimmed = value.trim();
        if trimmed.chars().count() > 100 {
            return Err(SupplierError::Validation(
                "Supplier alias must not exceed 100 characters".into(),
            ));
        }
        Ok(Self(trimmed.to_owned()))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}
