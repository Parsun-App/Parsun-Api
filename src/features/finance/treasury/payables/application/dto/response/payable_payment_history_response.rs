use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PayablePaymentHistoryResponse {
    pub id: Uuid,
    pub payment_number: String,
    pub supplier_id: Uuid,
    pub supplier_name: String,
    pub amount: f64,
    pub applied_amount: f64,
    pub payment_method_name: Option<String>,
    pub status: String,
    pub source: String,
    pub reference_number: Option<String>,
    pub payment_date: Option<String>,
    pub notes: Option<String>,
    pub voucher_url: Option<String>,
    pub created_at: Option<String>,
    pub created_by_name: Option<String>,
    pub purchase_number: Option<String>,
}
