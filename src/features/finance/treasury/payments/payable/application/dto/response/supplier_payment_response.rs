use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplierPaymentResponse {
    pub id: Uuid,
    pub payment_number: String,
    pub supplier_id: Uuid,
    pub amount: f64,
    pub applied_amount: f64,
    pub payment_method_id: Option<Uuid>,
    pub source: String,
    pub reference_number: Option<String>,
    pub payment_date: String,
    pub notes: Option<String>,
    pub status: String,
    pub voucher_url: Option<String>,
    pub created_at: String,
}
