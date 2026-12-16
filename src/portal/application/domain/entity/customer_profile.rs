use laravel::numeric::Decimal;
use uuid::Uuid;

use super::address::Address;

#[derive(Debug, Clone)]
pub struct CustomerProfile {
    pub id: Uuid,
    pub code: i64,
    pub legal_name: String,
    pub kind: String,
    pub rif: String,
    pub alias: Option<String>,
    pub payment_type: String,
    pub credit_days: i32,
    pub credit_limit: Decimal,
    pub current_balance: Decimal,
    pub active: bool,
    pub portal_access: bool,
    pub price_type_id: Option<Uuid>,
    pub notes: Option<String>,
    pub emails: Vec<String>,
    pub phones: Vec<String>,
    pub addresses: Vec<Address>,
}
