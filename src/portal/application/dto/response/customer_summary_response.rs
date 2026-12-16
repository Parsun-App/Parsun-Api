use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerSummaryResponse {
    pub id: Uuid,
    pub legal_name: String,
    pub rif: String,
    pub alias: Option<String>,
    pub price_type_id: Option<Uuid>,
    pub payment_type: Option<String>,
}
