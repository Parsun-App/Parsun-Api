use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct InvoiceLine {
    pub id: Uuid,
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
    pub allocations: Vec<InvoiceLineAllocation>,
}

#[derive(Debug, Clone)]
pub struct InvoiceLineAllocation {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub warehouse_code: Option<String>,
    pub warehouse_name: Option<String>,
    pub available: Decimal,
    pub allocated: Decimal,
}
