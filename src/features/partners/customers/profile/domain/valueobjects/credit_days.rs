use super::super::entity::customer::CustomerError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreditDays(i32);

impl CreditDays {
    pub fn new(value: i32) -> Result<Self, CustomerError> {
        if !(0..=365).contains(&value) {
            return Err(CustomerError::Validation(
                "Credit days must be between 0 and 365".into(),
            ));
        }
        Ok(Self(value))
    }

    pub fn value(&self) -> i32 {
        self.0
    }
}
