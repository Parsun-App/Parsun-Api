use serde::Serialize;
use uuid::Uuid;

use super::PortalOrderItemResponse;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalOrderDetailResponse {
    pub id: Uuid,
    pub number: String,
    pub order_number: String,
    pub date: Option<String>,
    pub status: String,
    pub total: f64,
    pub subtotal: f64,
    pub notes: Option<String>,
    pub created_by_name: Option<String>,
    pub created_at: Option<String>,
    pub invoice_number: Option<String>,
    pub items: Vec<PortalOrderItemResponse>,
    pub lines: Vec<PortalOrderItemResponse>,
}
