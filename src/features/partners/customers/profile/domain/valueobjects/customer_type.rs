use super::super::entity::customer::CustomerError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomerType {
    Individual,
    Business,
    Government,
    NonProfit,
}

impl CustomerType {
    pub fn parse(raw: &str) -> Result<Self, CustomerError> {
        match raw {
            "INDIVIDUAL" => Ok(Self::Individual),
            "BUSINESS" => Ok(Self::Business),
            "GOVERNMENT" => Ok(Self::Government),
            "NON_PROFIT" => Ok(Self::NonProfit),
            _ => Err(CustomerError::Validation(format!(
                "No enum constant CustomerType.{raw}"
            ))),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Individual => "INDIVIDUAL",
            Self::Business => "BUSINESS",
            Self::Government => "GOVERNMENT",
            Self::NonProfit => "NON_PROFIT",
        }
    }
}
