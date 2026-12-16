use laravel::db;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, db::FromRow)]
pub struct CustomerProfileRow {
    pub id: Uuid,
    pub code: i64,
    pub legal_name: String,
    pub kind: String,
    pub rif: String,
    pub alias: Option<String>,
    pub credit_days: i32,
    pub credit_limit: Decimal,
    pub current_balance: Decimal,
    pub active: bool,
    pub portal_access: bool,
    pub price_type_id: Option<Uuid>,
    pub notes: Option<String>,
}
