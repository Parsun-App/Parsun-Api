use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceDueResponse {
    pub customer_id: Uuid,
    pub customer_name: String,
    pub amount: f64,
}
