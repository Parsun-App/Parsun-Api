use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditActorResponse {
    pub id: Option<Uuid>,
    pub name: String,
    pub photo_url: Option<String>,
}
