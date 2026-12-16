use laravel::db;
use uuid::Uuid;

#[derive(Debug, db::FromRow)]
pub struct CustomerRow {
    pub id: Uuid,
    pub legal_name: String,
    pub rif: String,
    pub alias: Option<String>,
    pub email: Option<String>,
    pub portal_password: Option<String>,
    pub active: bool,
    pub portal_access: bool,
    pub price_type_id: Option<Uuid>,
    pub created_at: String,
    pub updated_at: String,
}
