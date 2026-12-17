#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaymentSource {
    PaymentMethod,
    CustomerBalance,
}

impl PaymentSource {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PaymentMethod => "PAYMENT_METHOD",
            Self::CustomerBalance => "CUSTOMER_BALANCE",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "CUSTOMER_BALANCE" => Self::CustomerBalance,
            _ => Self::PaymentMethod,
        }
    }
}
