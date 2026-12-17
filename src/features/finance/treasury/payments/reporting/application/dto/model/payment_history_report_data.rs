use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PaymentHistoryReportData {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
    #[serde(rename = "type")]
    pub type_filter: Option<String>,
    pub method: Option<String>,
}
