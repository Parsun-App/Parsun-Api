use serde::Serialize;
use serde_json::Value;

use super::address_response::AddressResponse;
use super::email_response::EmailResponse;
use super::phone_response::PhoneResponse;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplierDetailResponse {
    pub id: String,
    pub code: i64,
    pub legal_name: String,
    pub alias: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub rif: String,
    pub credit_days: i32,
    pub credit_limit: Value,
    pub active: bool,
    pub deletable: bool,
    pub notes: Option<String>,
    pub created_at: String,
    pub emails: Vec<EmailResponse>,
    pub phones: Vec<PhoneResponse>,
    pub addresses: Vec<AddressResponse>,
}
