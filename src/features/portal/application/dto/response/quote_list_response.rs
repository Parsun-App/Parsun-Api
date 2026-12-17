use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuoteListResponse {
    pub id: Uuid,
    pub quote_number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub customer_rif: String,
    pub status: String,
    pub expiry_date: Option<String>,
    pub subtotal: f64,
    pub created_by: Option<Uuid>,
    pub created_by_name: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub stock_assigned: bool,
}
