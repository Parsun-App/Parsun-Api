use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockReportResponse {
    pub warehouse_name: String,
    pub product_name: String,
    pub sku: String,
    pub category_name: String,
    pub quantity: f64,
    pub purchase_price: f64,
    pub base_unit: String,
    pub status: String,
}
