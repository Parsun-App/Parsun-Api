use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct StockCatalogEntry {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub category_id: Uuid,
    pub category_name: String,
    pub composite: bool,
    pub active: bool,
    pub base_unit: String,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
    pub total_stock: Decimal,
}
