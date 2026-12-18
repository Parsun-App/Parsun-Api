use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseDueResponse {
    pub supplier_id: Uuid,
    pub supplier_name: String,
    pub amount: f64,
}
