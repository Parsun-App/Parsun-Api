use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Stock {
    pub warehouse_id: Uuid,
    pub warehouse_code: Option<String>,
    pub warehouse_name: String,
    pub quantity: Decimal,
    pub reserved: Decimal,
    pub available: Decimal,
}

#[derive(Debug, Clone)]
pub struct SalesProductCatalogEntry {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub category_id: Uuid,
    pub category_name: String,
    pub composite: bool,
    pub active: bool,
    pub photo: Option<String>,
    pub customer_price: Option<Decimal>,
    pub total_stock: Decimal,
    pub base_unit: String,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
    pub stock: Vec<Stock>,
}
