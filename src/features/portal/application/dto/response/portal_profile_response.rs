use serde::Serialize;
use uuid::Uuid;

use super::AddressResponse;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalProfileResponse {
    pub id: Uuid,
    pub code: i64,
    pub legal_name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub rif: String,
    pub alias: Option<String>,
    pub payment_type: String,
    pub credit_days: i32,
    pub credit_limit: f64,
    pub current_balance: f64,
    pub active: bool,
    pub portal_access: bool,
    pub price_type_id: Option<Uuid>,
    pub notes: Option<String>,
    pub emails: Vec<String>,
    pub phones: Vec<String>,
    pub addresses: Vec<AddressResponse>,
}
