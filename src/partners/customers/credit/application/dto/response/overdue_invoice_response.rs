use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverdueInvoiceResponse {
    pub invoice_number: String,
    pub amount: Value,
    pub due_date: String,
    pub days_overdue: i32,
}
