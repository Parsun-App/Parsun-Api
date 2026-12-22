use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalPaymentListResponse {
    pub id: Uuid,
    pub number: String,
    pub payment_number: String,
    pub date: String,
    pub payment_date: String,
    pub method: String,
    pub status: String,
    pub amount: f64,
    pub balance_amount: f64,
    pub cash_amount: f64,
    pub applied_amount: f64,
    pub is_advance: bool,
    pub reference: Option<String>,
    pub reference_number: Option<String>,
    pub created_at: Option<String>,
    pub payment_splits: Vec<super::payment_split_response::PaymentSplitResponse>,
}
