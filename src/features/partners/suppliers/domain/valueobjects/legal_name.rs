use super::super::entity::supplier::SupplierError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegalName(String);

impl LegalName {
    pub fn new(value: &str) -> Result<Self, SupplierError> {
        if value.trim().is_empty() {
            return Err(SupplierError::Validation(
                "Legal name cannot be null or blank".into(),
            ));
        }
        let trimmed = value.trim();
        let length = trimmed.chars().count();
        if !(2..=200).contains(&length) {
            return Err(SupplierError::Validation(
                "Legal name must be between 2 and 200 characters".into(),
            ));
        }
        Ok(Self(trimmed.to_owned()))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}
