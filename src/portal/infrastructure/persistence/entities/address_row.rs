use laravel::db;
use uuid::Uuid;

#[derive(Debug, db::FromRow)]
pub struct AddressRow {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub address: String,
    pub billing: bool,
    pub active: bool,
}
