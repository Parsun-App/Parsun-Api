use laravel::db;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, db::FromRow)]
pub struct InvoiceLineRow {
    pub id: Uuid,
    pub invoice_id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub product_code: String,
    pub quantity: Decimal,
    pub returned_quantity: Decimal,
    pub unit_price: Decimal,
    pub line_total: Decimal,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
    pub base_quantity: Decimal,
}

#[derive(Debug, db::FromRow)]
pub struct InvoiceAllocationRow {
    pub id: Uuid,
    pub invoice_line_id: Uuid,
    pub warehouse_id: Uuid,
    pub warehouse_code: Option<String>,
    pub warehouse_name: Option<String>,
    pub available: Decimal,
    pub allocated: Decimal,
}
