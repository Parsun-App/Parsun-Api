use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceListResponse {
    pub id: Uuid,
    pub invoice_number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub status: String,
    pub status_label: String,
    pub payment_type: String,
    pub subtotal: f64,
    pub total: f64,
    pub paid_amount: f64,
    pub credit_applied: f64,
    pub debit_applied: f64,
    pub line_count: i64,
    pub order_id: Option<Uuid>,
    pub order_number: Option<String>,
    pub created_at: String,
    pub issue_date: String,
    pub due_date: String,
    pub return_status: Option<String>,
    pub overdue: bool,
}
