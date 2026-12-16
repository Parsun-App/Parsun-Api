use laravel::db;
use uuid::Uuid;

#[derive(Debug, db::FromRow)]
pub struct PaymentMethodRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub active: bool,
    pub created_at: String,
    pub updated_at: String,
}
