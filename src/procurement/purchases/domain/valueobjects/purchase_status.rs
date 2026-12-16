#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PurchaseStatus {
    Draft,
    Manufacturing,
    Sent,
    Receiving,
    Confirmed,
    Paid,
    PartiallyPaid,
    Overdue,
    Cancelled,
    PartialReturn,
    FullyReturned,
}

impl PurchaseStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Manufacturing => "MANUFACTURING",
            Self::Sent => "SENT",
            Self::Receiving => "RECEIVING",
            Self::Confirmed => "CONFIRMED",
            Self::Paid => "PAID",
            Self::PartiallyPaid => "PARTIALLY_PAID",
            Self::Overdue => "OVERDUE",
            Self::Cancelled => "CANCELLED",
            Self::PartialReturn => "PARTIAL_RETURN",
            Self::FullyReturned => "FULLY_RETURNED",
        }
    }

    pub fn from_db(value: &str) -> Self {
        match value.to_uppercase().as_str() {
            "MANUFACTURING" => Self::Manufacturing,
            "SENT" => Self::Sent,
            "RECEIVING" => Self::Receiving,
            "CONFIRMED" => Self::Confirmed,
            "PAID" => Self::Paid,
            "PARTIALLY_PAID" => Self::PartiallyPaid,
            "OVERDUE" => Self::Overdue,
            "CANCELLED" => Self::Cancelled,
            "PARTIAL_RETURN" => Self::PartialReturn,
            "FULLY_RETURNED" => Self::FullyReturned,
            _ => Self::Draft,
        }
    }

    pub fn is_pre_confirmation(&self) -> bool {
        matches!(self, Self::Draft | Self::Manufacturing | Self::Sent | Self::Receiving)
    }

    pub fn has_received_stock(&self) -> bool {
        matches!(self, Self::Confirmed | Self::Paid | Self::PartiallyPaid | Self::Overdue)
    }

    pub fn can_return(&self) -> bool {
        !matches!(self, Self::Cancelled | Self::FullyReturned)
    }
}
