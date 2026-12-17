use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplierCreateResponse {
    pub id: String,
    pub code: i64,
    pub legal_name: String,
    pub alias: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub rif: String,
    pub credit_days: i32,
    pub credit_limit: Value,
}
