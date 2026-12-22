use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingPaymentSplitResponse {
    pub id: Uuid,
    pub payment_method_id: Option<Uuid>,
    pub payment_method_name: Option<String>,
    pub source: String,
    pub amount: f64,
    pub reference_number: Option<String>,
    pub voucher_url: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingPaymentResponse {
    pub id: Uuid,
    pub payment_number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub amount: f64,
    pub balance_amount: f64,
    pub cash_amount: f64,
    pub payment_method_name: Option<String>,
    pub status: String,
    pub source: String,
    pub is_advance: bool,
    pub payment_date: Option<String>,
    pub created_at: Option<String>,
    pub invoice_number: Option<String>,
    pub invoice_count: i64,
    pub reference_number: Option<String>,
    pub notes: Option<String>,
    pub voucher_url: Option<String>,
    pub created_by_name: Option<String>,
    pub payment_splits: Vec<PendingPaymentSplitResponse>,
}
