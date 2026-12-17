use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct AuditDateRangeResponse {
    pub min: Option<String>,
    pub max: Option<String>,
}
