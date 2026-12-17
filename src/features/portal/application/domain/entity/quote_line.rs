use laravel::numeric::Decimal;
use uuid::Uuid;

use super::warehouse_stock_info::WarehouseStockInfo;

#[derive(Debug, Clone)]
pub struct QuoteLine {
    pub id: Uuid,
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
    pub allocations: Vec<QuoteAllocation>,
    pub warehouse_stocks: Vec<WarehouseStockInfo>,
}

#[derive(Debug, Clone)]
pub struct QuoteAllocation {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub warehouse_name: String,
    pub allocated_quantity: Decimal,
}
