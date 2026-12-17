use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomerAddress {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub address: String,
    pub billing: bool,
    pub active: bool,
    pub created_at: String,
}

impl CustomerAddress {
    pub fn create(
        customer_id: Uuid,
        address: String,
        billing: bool,
        active: bool,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            customer_id,
            address,
            billing,
            active,
            created_at: String::new(),
        }
    }
}
