#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupplierPaymentNumber(pub String);

impl SupplierPaymentNumber {
    pub fn of(year: i32, sequence: i32) -> Self {
        Self(format!("SPAY-{year}-{sequence:04}"))
    }
    pub fn value(&self) -> String {
        self.0.clone()
    }
}
