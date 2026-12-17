use serde::Serialize;

use crate::features::platform::audit::application::dto::response::audit_action_option_response::AuditActionOptionResponse;
use crate::features::platform::audit::application::dto::response::audit_actor_option_response::AuditActorOptionResponse;
use crate::features::platform::audit::application::dto::response::audit_date_range_response::AuditDateRangeResponse;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditFilterOptionsResponse {
    pub actions: Vec<AuditActionOptionResponse>,
    pub actors: Vec<AuditActorOptionResponse>,
    pub date_range: AuditDateRangeResponse,
}
