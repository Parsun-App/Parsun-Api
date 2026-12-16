use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalInvoiceListResponse {
    pub id: Uuid,
    pub number: String,
    pub invoice_number: String,
    pub date: Option<String>,
    pub due_date: Option<String>,
    pub status: String,
    pub total: f64,
    pub subtotal: f64,
    pub balance: f64,
    pub paid_amount: f64,
    pub payment_type: String,
    pub created_at: Option<String>,
    pub pending_approval_amount: f64,
}
