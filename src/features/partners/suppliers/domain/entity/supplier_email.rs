use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupplierEmail {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub email: String,
}

impl SupplierEmail {
    pub fn create(supplier_id: Uuid, email: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            supplier_id,
            email,
        }
    }
}
