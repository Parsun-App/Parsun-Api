use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditActorOptionResponse {
    pub id: Uuid,
    pub name: String,
    pub photo_url: Option<String>,
    pub count: i64,
}
