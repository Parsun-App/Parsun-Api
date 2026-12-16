use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerListResponse {
    pub id: String,
    pub code: i64,
    pub alias: String,
    pub legal_name: String,
    pub rif: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub active: bool,
    pub payment_type: String,
    pub deletable: bool,
    pub portal_access: bool,
}
