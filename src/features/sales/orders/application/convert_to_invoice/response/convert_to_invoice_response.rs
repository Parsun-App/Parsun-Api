use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertToInvoiceResponse {
    pub order_id: Uuid,
    pub order_number: String,
    pub order_status: String,
    pub invoice_id: Uuid,
    pub invoice_number: String,
}
