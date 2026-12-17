use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::features::platform::audit::application::dto::response::audit_actor_response::AuditActorResponse;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditEventResponse {
    pub id: Uuid,
    pub module: String,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub entity_label: String,
    pub secondary_label: Option<String>,
    pub action: String,
    pub actor: AuditActorResponse,
    pub occurred_at: String,
    pub description_key: String,
    pub description_args: Vec<String>,
    pub metadata: Value,
}
