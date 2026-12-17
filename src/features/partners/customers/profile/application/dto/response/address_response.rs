use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddressResponse {
    pub id: String,
    pub customer_id: String,
    pub address: String,
    pub billing: bool,
    pub active: bool,
}
