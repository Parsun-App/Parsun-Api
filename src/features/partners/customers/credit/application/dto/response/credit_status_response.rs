use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use super::overdue_invoice_response::OverdueInvoiceResponse;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreditStatusResponse {
    pub customer_id: Uuid,
    pub customer_name: String,
    pub customer_rif: String,
    pub credit_limit: Value,
    pub pending_balance: Value,
    pub customer_balance: Value,
    pub available_credit: Value,
    pub overdue_invoices: Vec<OverdueInvoiceResponse>,
    pub has_overdue: bool,
    pub can_create_credit_invoice: bool,
}
