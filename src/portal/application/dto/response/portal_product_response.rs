use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalProductResponse {
    pub id: String,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<String>,
    pub category_name: String,
    pub active: bool,
    pub photo: Option<String>,
    pub price: f64,
    pub available_stock: f64,
}
