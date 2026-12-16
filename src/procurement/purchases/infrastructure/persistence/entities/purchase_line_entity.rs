#[derive(Debug, laravel::db::FromRow)]
pub struct PurchaseLineRow {
    pub id: uuid::Uuid,
    pub product_id: uuid::Uuid,
    pub product_name: Option<String>,
    pub product_code: Option<String>,
    pub quantity: f64,
    pub unit_cost: f64,
    pub line_total: f64,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
    pub base_quantity: f64,
}

#[derive(Debug, laravel::db::FromRow)]
pub struct PurchaseLineJoinRow {
    pub line_id: uuid::Uuid,
    pub product_id: uuid::Uuid,
    pub product_name: Option<String>,
    pub product_code: Option<String>,
    pub quantity: f64,
    pub unit_cost: f64,
    pub line_total: f64,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
    pub base_quantity: f64,
    pub allocation_id: Option<uuid::Uuid>,
    pub warehouse_id: Option<uuid::Uuid>,
    pub allocation_quantity: Option<f64>,
}
