use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerInvoiceDebtResponse {
    pub invoice_id: Uuid,
    pub invoice_number: String,
    pub status: String,
    pub invoice_date: Option<String>,
    pub due_date: Option<String>,
    pub subtotal: f64,
    pub returned_total: f64,
    pub total_paid: f64,
    pub credit_applied: f64,
    pub debit_applied: f64,
    pub total: f64,
    pub balance: f64,
    pub pending_payment_id: Option<Uuid>,
    pub pending_payment_status: Option<String>,
}
