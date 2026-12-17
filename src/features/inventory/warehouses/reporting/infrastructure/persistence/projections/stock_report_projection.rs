use laravel::db;

#[derive(Debug, Clone, db::FromRow)]
pub struct StockReportProjection {
    pub warehouse_name: String,
    pub product_name: String,
    pub sku: String,
    pub category_name: String,
    pub quantity: f64,
    pub purchase_price: f64,
    pub base_unit: String,
}
