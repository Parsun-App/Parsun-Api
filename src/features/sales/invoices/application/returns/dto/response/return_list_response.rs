use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReturnListResponse {
    pub id: Uuid,
    pub return_number: String,
    pub invoice_id: Uuid,
    pub invoice_number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub return_type: String,
    pub reason: String,
    pub total: f64,
    pub line_count: i64,
    pub status: String,
    pub created_at: String,
}
