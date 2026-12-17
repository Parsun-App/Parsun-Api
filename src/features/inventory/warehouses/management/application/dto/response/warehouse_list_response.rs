use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WarehouseListResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub state: Option<String>,
    pub municipality: Option<String>,
    pub active: bool,
    pub deletable: bool,
    pub created_at: String,
}
