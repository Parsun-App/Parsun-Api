use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupplierAddress {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub address: String,
    pub billing: bool,
    pub active: bool,
    pub created_at: String,
}

impl SupplierAddress {
    pub fn create(
        supplier_id: Uuid,
        address: String,
        billing: bool,
        active: bool,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            supplier_id,
            address,
            billing,
            active,
            created_at: String::new(),
        }
    }
}
