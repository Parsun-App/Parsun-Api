use serde::Serialize;
use uuid::Uuid;

use super::PortalQuoteItemResponse;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalQuoteDetailResponse {
    pub id: Uuid,
    pub number: String,
    pub quote_number: String,
    pub date: Option<String>,
    pub status: String,
    pub total: f64,
    pub subtotal: f64,
    pub notes: Option<String>,
    pub expiry_date: Option<String>,
    pub order_number: Option<String>,
    pub created_by_name: Option<String>,
    pub created_at: Option<String>,
    pub items: Vec<PortalQuoteItemResponse>,
    pub lines: Vec<PortalQuoteItemResponse>,
}
