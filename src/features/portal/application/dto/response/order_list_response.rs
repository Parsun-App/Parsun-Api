use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderListResponse {
    pub id: Uuid,
    pub order_number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub status: String,
    pub subtotal: f64,
    pub line_count: i64,
    pub invoice_id: Option<Uuid>,
    pub created_at: Option<String>,
    pub stock_assigned: bool,
}
