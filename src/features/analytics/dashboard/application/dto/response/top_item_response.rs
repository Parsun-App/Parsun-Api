use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct TopItemResponse {
    pub id: String,
    pub name: String,
    pub total: f64,
}
