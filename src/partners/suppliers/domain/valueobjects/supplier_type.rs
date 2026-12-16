use super::super::entity::supplier::SupplierError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupplierType {
    Natural,
    Juridico,
}

impl SupplierType {
    pub fn parse(raw: &str) -> Result<Self, SupplierError> {
        match raw {
            "NATURAL" => Ok(Self::Natural),
            "JURIDICO" => Ok(Self::Juridico),
            _ => Err(SupplierError::Validation(format!(
                "No enum constant SupplierType.{raw}"
            ))),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Natural => "NATURAL",
            Self::Juridico => "JURIDICO",
        }
    }
}
