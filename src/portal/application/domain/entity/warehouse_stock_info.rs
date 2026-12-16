use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct WarehouseStockInfo {
    pub warehouse_id: Uuid,
    pub warehouse_name: String,
    pub available: Decimal,
}
