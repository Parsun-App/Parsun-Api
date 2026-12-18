use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SupplierPaymentId(pub Uuid);

impl SupplierPaymentId {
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
