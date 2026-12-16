use super::super::entity::customer::CustomerError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomerAlias(String);

impl CustomerAlias {
    pub fn new(value: &str) -> Result<Self, CustomerError> {
        if value.trim().is_empty() {
            return Err(CustomerError::Validation(
                "Customer alias cannot be null or blank".into(),
            ));
        }
        let trimmed = value.trim();
        let length = trimmed.chars().count();
        if length < 2 || length > 100 {
            return Err(CustomerError::Validation(
                "Customer alias must be between 2 and 100 characters".into(),
            ));
        }
        Ok(Self(trimmed.to_owned()))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}
