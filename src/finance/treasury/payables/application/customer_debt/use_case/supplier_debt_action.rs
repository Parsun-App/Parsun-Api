#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupplierDebtAction {
    PayAll,
    PayPartial,
    Refund,
}

impl SupplierDebtAction {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "PAY_ALL" => Some(Self::PayAll),
            "PAY_PARTIAL" => Some(Self::PayPartial),
            "REFUND" => Some(Self::Refund),
            _ => None,
        }
    }
}
