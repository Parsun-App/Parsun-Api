use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhoneResponse {
    pub id: String,
    pub customer_id: String,
    pub phone: String,
}
