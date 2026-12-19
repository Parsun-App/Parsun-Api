use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceivablesSummaryResponse {
    pub total_debt: f64,
    pub total_customers_with_debt: i64,
    pub total_invoices_with_debt: i64,
    pub overdue_debt: f64,
    pub current_debt: f64,
    pub calculated_at: String,
}
