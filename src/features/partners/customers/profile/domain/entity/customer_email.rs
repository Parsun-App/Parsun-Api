use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomerEmail {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub email: String,
}

impl CustomerEmail {
    pub fn create(customer_id: Uuid, email: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            customer_id,
            email,
        }
    }
}
