use laravel::db;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, db::FromRow)]
pub struct QuoteLineRow {
    pub id: Uuid,
    pub quote_id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub product_code: String,
    pub category_id: Option<Uuid>,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub line_total: Decimal,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
    pub base_quantity: Decimal,
}

#[derive(Debug, db::FromRow)]
pub struct QuoteAllocationRow {
    pub id: Uuid,
    pub quote_line_id: Uuid,
    pub warehouse_id: Uuid,
    pub warehouse_name: String,
    pub allocated_quantity: Decimal,
}
