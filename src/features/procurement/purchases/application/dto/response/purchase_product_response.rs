use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseProductResponse {
    pub id: String,
    pub code: String,
    pub name: String,
    pub category_id: String,
    pub category_name: String,
    pub active: bool,
    pub base_unit: String,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
    pub stock: f64,
    pub stock_items: Vec<WarehouseStockItem>,
    pub purchase_price: Option<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WarehouseStockItem {
    pub warehouse_id: String,
    pub warehouse_code: String,
    pub warehouse_name: String,
    pub quantity: f64,
    pub reserved: f64,
    pub available: f64,
}
