use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomerPhone {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub phone: String,
}

impl CustomerPhone {
    pub fn create(customer_id: Uuid, phone: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            customer_id,
            phone,
        }
    }
}
