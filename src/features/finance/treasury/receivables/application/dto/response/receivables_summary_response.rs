use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceivablesSummaryResponse {
    pub total_debt: f64,
    pub total_customers_with_debt: i64,
    pub total_invoices_with_debt: i64,
    pub total_pending_validation_amount: f64,
    pub total_customer_balance: f64,
    pub overdue_debt: f64,
    pub overdue_invoices_count: i64,
    pub overdue_customers_count: i64,
    pub current_debt: f64,
    pub current_invoices_count: i64,
    pub current_customers_count: i64,
    pub calculated_at: String,
}
