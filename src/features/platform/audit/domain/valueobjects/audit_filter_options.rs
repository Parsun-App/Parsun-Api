use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct ActionCount {
    pub value: String,
    pub label_key: String,
    pub count: i64,
}

#[derive(Debug, Clone)]
pub struct ActorCount {
    pub id: Uuid,
    pub name: String,
    pub photo_url: Option<String>,
    pub count: i64,
}

#[derive(Debug, Clone)]
pub struct DateRange {
    pub min: Option<String>,
    pub max: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AuditFilterOptions {
    pub actions: Vec<ActionCount>,
    pub actors: Vec<ActorCount>,
    pub date_range: DateRange,
}
