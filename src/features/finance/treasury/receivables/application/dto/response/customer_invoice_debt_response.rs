use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingPaymentSummaryResponse {
    pub id: Uuid,
    pub amount: f64,
    pub status: String,
    pub registered_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerInvoiceDebtResponse {
    pub invoice_id: Uuid,
    pub invoice_number: String,
    pub status: String,
    pub display_status: String,
    pub invoice_date: Option<String>,
    pub due_date: Option<String>,
    pub subtotal: f64,
    pub returned_total: f64,
    pub total_paid: f64,
    pub credit_applied: f64,
    pub debit_applied: f64,
    pub total: f64,
    pub balance: f64,
    pub real_balance: f64,
    pub pending_payment: Option<PendingPaymentSummaryResponse>,
    pub pending_payment_id: Option<Uuid>,
    pub pending_payment_status: Option<String>,
    pub merchant_id: Option<Uuid>,
    pub merchant_name: Option<String>,
    pub line_count: i64,
    pub has_delivery_file: Option<bool>,
}
