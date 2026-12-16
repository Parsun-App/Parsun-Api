use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalQuoteListResponse {
    pub id: Uuid,
    pub number: String,
    pub quote_number: String,
    pub date: Option<String>,
    pub expiry_date: Option<String>,
    pub status: String,
    pub total: f64,
    pub subtotal: f64,
    pub items: i64,
    pub created_at: Option<String>,
}
