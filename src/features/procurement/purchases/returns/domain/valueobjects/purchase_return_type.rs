use crate::features::procurement::purchases::returns::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PurchaseReturnType {
    Automatic,
    Manual,
}

impl PurchaseReturnType {
    pub fn parse(value: &str) -> Result<Self, PurchaseReturnError> {
        match value.trim().to_uppercase().as_str() {
            "AUTOMATIC" => Ok(Self::Automatic),
            "MANUAL" => Ok(Self::Manual),
            _ => Err(PurchaseReturnError::Validation(format!(
                "Invalid purchase return type: {value}"
            ))),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Automatic => "AUTOMATIC",
            Self::Manual => "MANUAL",
        }
    }
}
