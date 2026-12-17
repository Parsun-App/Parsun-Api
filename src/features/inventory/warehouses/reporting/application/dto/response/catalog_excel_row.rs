#[derive(Debug, Clone)]
pub struct CatalogExcelRow {
    pub product_name: String,
    pub sku: String,
    pub category_name: String,
    pub warehouse_name: String,
    pub stock: f64,
}
