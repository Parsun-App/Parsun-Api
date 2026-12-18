use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationResponse {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub kind: String,
    pub title: String,
    pub message: String,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    #[serde(rename = "isRead")]
    pub is_read: bool,
    pub created_at: String,
    pub read_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UnreadCountResponse {
    pub count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModulePreferenceResponse {
    pub module: String,
    pub label_key: String,
    pub enabled: bool,
}

#[derive(Debug, Serialize)]
pub struct PreferencesResponse {
    pub enabled: bool,
    pub modules: Vec<ModulePreferenceResponse>,
}
