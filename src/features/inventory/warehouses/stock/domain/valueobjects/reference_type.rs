use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReferenceType {
    Order,
    Invoice,
    Return,
    Transfer,
    Purchase,
    PurchaseReturn,
    Manual,
}

impl ReferenceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Order => "ORDER",
            Self::Invoice => "INVOICE",
            Self::Return => "RETURN",
            Self::Transfer => "TRANSFER",
            Self::Purchase => "PURCHASE",
            Self::PurchaseReturn => "PURCHASE_RETURN",
            Self::Manual => "MANUAL",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "ORDER" => Some(Self::Order),
            "INVOICE" => Some(Self::Invoice),
            "RETURN" => Some(Self::Return),
            "TRANSFER" => Some(Self::Transfer),
            "PURCHASE" => Some(Self::Purchase),
            "PURCHASE_RETURN" => Some(Self::PurchaseReturn),
            "MANUAL" => Some(Self::Manual),
            _ => None,
        }
    }
}
