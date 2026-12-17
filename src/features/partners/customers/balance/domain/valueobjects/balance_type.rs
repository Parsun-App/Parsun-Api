#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BalanceType {
    Advanced,
    Returns,
    Payments,
    Invoices,
    Refund,
    CreditNote,
}

impl BalanceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Advanced => "ADVANCED",
            Self::Returns => "RETURNS",
            Self::Payments => "PAYMENTS",
            Self::Invoices => "INVOICES",
            Self::Refund => "REFUND",
            Self::CreditNote => "CREDIT_NOTE",
        }
    }

    pub fn from_db(value: &str) -> Self {
        let trimmed = value.trim().to_uppercase();
        match trimmed.as_str() {
            "FAC" | "CHD" | "INVOICE" | "INVOICES" => Self::Invoices,
            "ADV" | "ADVANCED" => Self::Advanced,
            "RET" | "RETURNS" => Self::Returns,
            "PAY" | "PAYMENTS" => Self::Payments,
            "REF" | "REFUND" => Self::Refund,
            "CREDIT_NOTE" | "CN" => Self::CreditNote,
            _ => Self::Invoices,
        }
    }
}
