use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Address {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub address: String,
    pub billing: bool,
    pub active: bool,
}
