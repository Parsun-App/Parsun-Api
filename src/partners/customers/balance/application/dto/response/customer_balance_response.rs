use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerBalanceResponse {
    pub customer_id: Uuid,
    pub total_balance: Value,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}
