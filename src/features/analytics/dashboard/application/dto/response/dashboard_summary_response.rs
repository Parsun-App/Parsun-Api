use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSummaryResponse {
    pub monthly_sales: f64,
    pub monthly_collected: f64,
    pub monthly_expenses: f64,
    pub monthly_profit: f64,
    pub pending_orders: i64,
    pub pending_invoices: i64,
    pub overdue_invoices: i64,
    pub overdue_receivables: f64,
    pub low_stock_products: i64,
}
