#[derive(Debug, Clone)]
pub struct CatalogExcelRow {
    pub product_name: String,
    pub sku: String,
    pub category_name: String,
    pub composite: bool,
    pub total_stock: f64,
    pub active: bool,
}
