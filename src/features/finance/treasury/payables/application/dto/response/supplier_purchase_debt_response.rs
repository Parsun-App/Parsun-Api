use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplierPurchaseDebtResponse {
    pub purchase_id: Uuid,
    pub purchase_number: String,
    pub status: String,
    pub payment_type: Option<String>,
    pub issue_date: Option<String>,
    pub due_date: Option<String>,
    pub subtotal: f64,
    pub returned_total: f64,
    pub total_paid: f64,
    pub total: f64,
    pub balance: f64,
    pub pending_payment_id: Option<Uuid>,
    pub pending_payment_status: Option<String>,
}
