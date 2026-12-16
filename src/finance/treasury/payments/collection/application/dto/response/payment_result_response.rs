use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentResultResponse {
    pub id: Option<Uuid>,
    pub status: String,
    pub message: String,
    pub requires_validation: bool,
}
