use laravel::prelude::*;
use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct AuditListQuery {
    pub entity_type: Option<String>,
    pub entity_id: Option<Uuid>,
    pub module: Option<String>,
    pub action: Option<Vec<String>>,
    pub actor_id: Option<Uuid>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
}

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct AuditFilterOptionsQuery {
    pub entity_type: Option<String>,
    pub entity_id: Option<Uuid>,
    pub module: Option<String>,
}
