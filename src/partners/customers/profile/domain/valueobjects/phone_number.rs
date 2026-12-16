use super::super::entity::customer::CustomerError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoneNumber(String);

impl PhoneNumber {
    pub fn new(value: &str) -> Result<Self, CustomerError> {
        if value.trim().is_empty() {
            return Err(CustomerError::Validation(
                "Phone number cannot be null or blank".into(),
            ));
        }
        Ok(Self(value.trim().to_owned()))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}
