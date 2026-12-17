use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WarehouseDetailResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub address: Option<String>,
    pub state: Option<String>,
    pub municipality: Option<String>,
    pub postal_code: Option<String>,
    pub active: bool,
    pub deletable: bool,
    pub created_at: String,
    pub updated_at: String,
}
