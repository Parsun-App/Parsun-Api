use serde::Serialize;
use uuid::Uuid;

use super::quote_line_detail_response::QuoteLineDetailResponse;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuoteDetailResponse {
    pub id: Uuid,
    pub quote_number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub customer_rif: String,
    pub created_by: Option<Uuid>,
    pub created_by_name: Option<String>,
    pub status: String,
    pub expiry_date: Option<String>,
    pub notes: Option<String>,
    pub subtotal: f64,
    pub order_id: Option<Uuid>,
    pub order_number: Option<String>,
    pub invoice_id: Option<Uuid>,
    pub invoice_number: Option<String>,
    pub cancelled_at: Option<String>,
    pub cancelled_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub lines: Vec<QuoteLineDetailResponse>,
}
