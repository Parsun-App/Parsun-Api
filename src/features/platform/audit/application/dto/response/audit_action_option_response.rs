use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditActionOptionResponse {
    pub value: String,
    pub label_key: String,
    pub count: i64,
}
