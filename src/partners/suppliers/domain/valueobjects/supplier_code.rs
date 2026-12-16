#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SupplierCode(i64);

impl SupplierCode {
    pub fn new(value: i64) -> Result<Self, String> {
        if value <= 0 {
            return Err("Supplier code must be a positive number".into());
        }
        Ok(Self(value))
    }

    pub fn value(&self) -> i64 {
        self.0
    }
}
