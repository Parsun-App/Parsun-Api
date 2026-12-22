use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PaymentSplitResponse {
    pub id: Uuid,
    pub payment_method_id: Option<Uuid>,
    pub payment_method_name: Option<String>,
    pub source: String,
    pub amount: f64,
    pub reference_number: Option<String>,
    pub voucher_url: Option<String>,
}
