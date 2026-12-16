use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalOrderListResponse {
    pub id: Uuid,
    pub number: String,
    pub order_number: String,
    pub date: Option<String>,
    pub status: String,
    pub total: f64,
    pub subtotal: f64,
    pub items: i64,
    pub line_count: i64,
    pub created_at: Option<String>,
}
