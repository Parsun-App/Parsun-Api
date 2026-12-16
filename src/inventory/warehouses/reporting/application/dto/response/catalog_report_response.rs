use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogReportResponse {
    pub product_id: Uuid,
    pub product_name: String,
    pub sku: String,
    pub category_id: Uuid,
    pub category_name: String,
    pub composite: bool,
    pub warehouse_id: Uuid,
    pub warehouse_name: String,
    pub quantity: f64,
    pub base_unit: String,
    pub active: bool,
}
