use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MovementType {
    Entry,
    Exit,
    Adjustment,
    TransferIn,
    TransferOut,
    ComponentExit,
    ReturnEntry,
    CancelEntry,
    SaleExit,
    PurchaseReturnExit,
}

impl MovementType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Entry => "ENTRY",
            Self::Exit => "EXIT",
            Self::Adjustment => "ADJUSTMENT",
            Self::TransferIn => "TRANSFER_IN",
            Self::TransferOut => "TRANSFER_OUT",
            Self::ComponentExit => "COMPONENT_EXIT",
            Self::ReturnEntry => "RETURN_ENTRY",
            Self::CancelEntry => "CANCEL_ENTRY",
            Self::SaleExit => "SALE_EXIT",
            Self::PurchaseReturnExit => "PURCHASE_RETURN_EXIT",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "ENTRY" => Some(Self::Entry),
            "EXIT" => Some(Self::Exit),
            "ADJUSTMENT" => Some(Self::Adjustment),
            "TRANSFER_IN" => Some(Self::TransferIn),
            "TRANSFER_OUT" => Some(Self::TransferOut),
            "COMPONENT_EXIT" => Some(Self::ComponentExit),
            "RETURN_ENTRY" => Some(Self::ReturnEntry),
            "CANCEL_ENTRY" => Some(Self::CancelEntry),
            "SALE_EXIT" => Some(Self::SaleExit),
            "PURCHASE_RETURN_EXIT" => Some(Self::PurchaseReturnExit),
            _ => None,
        }
    }

    pub fn is_entry(&self) -> bool {
        matches!(
            self,
            Self::Entry | Self::TransferIn | Self::ReturnEntry | Self::CancelEntry
        )
    }

    pub fn is_exit(&self) -> bool {
        matches!(
            self,
            Self::Exit | Self::TransferOut | Self::ComponentExit | Self::SaleExit | Self::PurchaseReturnExit
        )
    }
}
