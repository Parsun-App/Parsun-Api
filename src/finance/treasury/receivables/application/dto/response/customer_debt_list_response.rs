use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerDebtListResponse {
    pub customer_id: Uuid,
    pub customer_name: String,
    pub customer_rif: String,
    pub total_debt: f64,
    pub pending_payments_amount: f64,
    pub pending_invoices_count: i64,
    pub oldest_invoice_date: Option<String>,
    pub credit_limit: f64,
    pub available_credit: f64,
    pub customer_balance: f64,
}
