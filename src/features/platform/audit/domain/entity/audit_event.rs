use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AuditEvent {
    pub id: Uuid,
    pub company_id: Uuid,
    pub module: String,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub entity_label: String,
    pub secondary_label: Option<String>,
    pub action: String,
    pub actor_id: Option<Uuid>,
    pub actor_name: String,
    pub actor_photo_url: Option<String>,
    pub occurred_at: String,
    pub description_key: String,
    pub description_args: Vec<String>,
    pub metadata: serde_json::Value,
    pub source: String,
}
