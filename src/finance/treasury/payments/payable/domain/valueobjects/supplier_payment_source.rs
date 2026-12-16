#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupplierPaymentSource {
    PaymentMethod,
    SupplierBalance,
}

impl SupplierPaymentSource {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PaymentMethod => "PAYMENT_METHOD",
            Self::SupplierBalance => "SUPPLIER_BALANCE",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "SUPPLIER_BALANCE" => Self::SupplierBalance,
            _ => Self::PaymentMethod,
        }
    }
}
