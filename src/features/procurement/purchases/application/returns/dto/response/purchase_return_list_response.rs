use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseReturnListResponse {
    pub id: Uuid,
    pub return_number: String,
    pub purchase_id: Uuid,
    pub purchase_number: String,
    pub supplier_id: Uuid,
    pub supplier_name: String,
    pub return_type: String,
    pub reason: String,
    pub total: f64,
    pub line_count: i64,
    pub status: String,
    pub created_at: String,
}
