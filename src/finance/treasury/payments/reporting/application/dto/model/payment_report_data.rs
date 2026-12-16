use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PaymentReportData {
    pub id: Uuid,
    pub payment_number: String,
    pub amount: f64,
    pub reference_number: Option<String>,
    pub notes: Option<String>,
    pub status: String,
    pub created_at: String,
}
