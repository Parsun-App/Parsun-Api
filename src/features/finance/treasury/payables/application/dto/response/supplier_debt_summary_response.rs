use serde::Serialize;
use uuid::Uuid;

use super::supplier_purchase_debt_response::SupplierPurchaseDebtResponse;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplierDebtSummaryResponse {
    pub supplier_id: Uuid,
    pub supplier_name: String,
    pub supplier_alias: String,
    pub supplier_rif: String,
    pub supplier_phone: Option<String>,
    pub supplier_email: Option<String>,
    pub total_debt: f64,
    pub pending_payments_amount: f64,
    pub available_debt: f64,
    pub credit_days: i32,
    pub credit_limit: f64,
    pub available_credit: f64,
    pub supplier_balance: f64,
    pub purchases_with_debt: Vec<SupplierPurchaseDebtResponse>,
    pub pending_payments_count: i64,
}
