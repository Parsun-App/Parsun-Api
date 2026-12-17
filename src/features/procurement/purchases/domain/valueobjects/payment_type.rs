use super::super::exceptions::PurchaseError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaymentType {
    Cash,
    Credit,
}

impl PaymentType {
    pub fn parse(value: &str) -> Result<Self, PurchaseError> {
        match value.trim().to_uppercase().as_str() {
            "CASH" => Ok(Self::Cash),
            "CREDIT" => Ok(Self::Credit),
            _ => Err(PurchaseError::Validation(format!(
                "Invalid payment type: {value}"
            ))),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Cash => "CASH",
            Self::Credit => "CREDIT",
        }
    }
}
