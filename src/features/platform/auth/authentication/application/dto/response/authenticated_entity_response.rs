use laravel::str::Uuid;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticatedEntityResponse {
    pub id: Uuid,
    pub email: String,
    pub user_name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub role: String,
    pub active: bool,
    pub created_at: String,
    pub updated_at: String,
    pub photo_path: Option<String>,
}
