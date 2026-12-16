use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BalanceTransactionResponse {
    pub id: Uuid,
    pub customer_id: Uuid,
    #[serde(rename = "type")]
    pub kind: String,
    pub amount: Value,
    pub reference_type: String,
    pub reference_id: Option<Uuid>,
    pub number: Option<String>,
    pub reference_number: Option<String>,
    pub created_by: Uuid,
    pub created_at: Option<String>,
}
