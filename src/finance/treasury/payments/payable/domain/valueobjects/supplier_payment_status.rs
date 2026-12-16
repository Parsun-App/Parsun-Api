#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupplierPaymentStatus {
    Pending,
    Applied,
    Cancelled,
    Rejected,
    Refund,
}

impl SupplierPaymentStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Applied => "APPLIED",
            Self::Cancelled => "CANCELLED",
            Self::Rejected => "REJECTED",
            Self::Refund => "REFUND",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.to_uppercase().as_str() {
            "PENDING" => Some(Self::Pending),
            "APPLIED" => Some(Self::Applied),
            "CANCELLED" => Some(Self::Cancelled),
            "REJECTED" => Some(Self::Rejected),
            "REFUND" => Some(Self::Refund),
            _ => None,
        }
    }
}
