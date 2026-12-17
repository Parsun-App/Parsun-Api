#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomerDebtAction {
    PayAll,
    PayPartial,
    Refund,
}

impl CustomerDebtAction {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "PAY_ALL" => Some(Self::PayAll),
            "PAY_PARTIAL" => Some(Self::PayPartial),
            "REFUND" => Some(Self::Refund),
            _ => None,
        }
    }
}
