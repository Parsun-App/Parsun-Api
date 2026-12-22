use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentListResponse {
    pub id: Uuid,
    pub payment_number: String,
    pub customer_id: Uuid,
    pub amount: f64,
    pub balance_amount: f64,
    pub cash_amount: f64,
    pub payment_method_id: Option<Uuid>,
    pub reference_number: Option<String>,
    pub payment_date: String,
    pub status: String,
    pub applied_amount: f64,
    pub created_at: Option<String>,
    pub target_invoice_id: Option<Uuid>,
    pub is_advance: bool,
    pub voucher_url: Option<String>,
    pub payment_splits: Vec<super::payment_split_response::PaymentSplitResponse>,
}
