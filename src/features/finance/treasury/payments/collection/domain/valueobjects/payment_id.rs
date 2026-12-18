use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaymentId(pub Uuid);

impl PaymentId {
    pub fn of(value: Uuid) -> Self {
        Self(value)
    }
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }
    pub fn value(&self) -> Uuid {
        self.0
    }
}
