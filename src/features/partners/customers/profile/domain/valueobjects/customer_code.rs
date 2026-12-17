#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CustomerCode(i64);

impl CustomerCode {
    pub fn new(value: i64) -> Result<Self, String> {
        if value <= 0 {
            return Err("Customer code must be a positive number".into());
        }
        Ok(Self(value))
    }

    pub fn value(&self) -> i64 {
        self.0
    }
}
