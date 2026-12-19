use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplierDebtListResponse {
    pub supplier_id: Uuid,
    pub supplier_name: String,
    pub supplier_alias: String,
    pub supplier_rif: String,
    pub total_debt: f64,
    pub pending_payments_amount: f64,
    pub pending_purchases_count: i64,
    pub oldest_due_date: Option<String>,
    pub credit_days: i32,
    pub credit_limit: f64,
    pub available_credit: f64,
    pub supplier_balance: f64,
}
