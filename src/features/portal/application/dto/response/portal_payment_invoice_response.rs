use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalPaymentInvoiceResponse {
    pub invoice_id: Uuid,
    pub invoice_number: Option<String>,
    pub allocated_amount: f64,
}
