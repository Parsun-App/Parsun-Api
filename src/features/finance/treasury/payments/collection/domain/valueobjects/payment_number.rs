#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentNumber(pub String);

impl PaymentNumber {
    pub fn of(year: i32, sequence: i32) -> Self {
        Self(format!("PAY-{year}-{sequence:04}"))
    }

    pub fn value(&self) -> String {
        self.0.clone()
    }
}
