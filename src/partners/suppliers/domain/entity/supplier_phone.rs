use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupplierPhone {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub phone: String,
}

impl SupplierPhone {
    pub fn create(supplier_id: Uuid, phone: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            supplier_id,
            phone,
        }
    }
}
