use laravel::str::Uuid;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentAccess {
    pub role_id: Uuid,
    pub role_name: String,
    pub department_id: Option<Uuid>,
    pub system_administrator: bool,
    pub permissions: Vec<String>,
}
