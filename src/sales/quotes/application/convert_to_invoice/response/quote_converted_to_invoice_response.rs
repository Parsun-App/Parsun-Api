use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuoteConvertedToInvoiceResponse {
    pub quote_id: Uuid,
    pub quote_number: String,
    pub invoice_id: Uuid,
    pub invoice_number: String,
}
