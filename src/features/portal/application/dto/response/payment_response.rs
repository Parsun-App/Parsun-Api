use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentResponse {
    pub id: Uuid,
    pub payment_number: String,
    pub customer_id: Uuid,
    pub amount: f64,
    pub balance_amount: f64,
    pub cash_amount: f64,
    pub payment_method_id: Option<Uuid>,
    pub reference_number: Option<String>,
    pub payment_date: String,
    pub notes: Option<String>,
    pub status: String,
    pub applied_amount: f64,
    pub created_by: Option<Uuid>,
    pub created_by_name: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub cancelled_reason: Option<String>,
    pub verified_by: Option<Uuid>,
    pub verified_by_name: Option<String>,
    pub verified_at: Option<String>,
    pub target_invoice_id: Option<Uuid>,
    pub is_advance: bool,
    pub voucher_url: Option<String>,
    pub payment_splits: Vec<super::payment_split_response::PaymentSplitResponse>,
}
