use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseListResponse {
    pub id: Uuid,
    pub purchase_number: String,
    pub supplier_id: Uuid,
    pub supplier_name: String,
    pub status: String,
    pub payment_type: String,
    pub issue_date: String,
    pub due_date: String,
    pub subtotal: f64,
    pub line_count: i64,
    pub created_at: String,
}
