use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuoteConvertedToOrderResponse {
    pub quote_id: Uuid,
    pub quote_number: String,
    pub order_id: Uuid,
    pub order_number: String,
}
