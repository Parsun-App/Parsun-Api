#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PurchaseFulfillmentStage {
    Manufacturing,
    Sent,
    Receiving,
}

impl PurchaseFulfillmentStage {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Manufacturing => "MANUFACTURING",
            Self::Sent => "SENT",
            Self::Receiving => "RECEIVING",
        }
    }
}
