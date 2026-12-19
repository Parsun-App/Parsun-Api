use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerDebtSummaryResponse {
    pub customer_id: Uuid,
    pub customer_name: Option<String>,
    pub customer_alias: Option<String>,
    pub customer_rif: Option<String>,
    pub customer_phone: Option<String>,
    pub customer_email: Option<String>,
    pub total_debt: f64,
    pub pending_payments_amount: f64,
    pub available_debt: f64,
    pub credit_limit: f64,
    pub available_credit: f64,
    pub customer_balance: f64,
    pub invoices_with_debt: i64,
    pub pending_payments_count: i64,
}
