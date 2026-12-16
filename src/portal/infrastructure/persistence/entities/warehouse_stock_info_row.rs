use laravel::db;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, db::FromRow)]
pub struct WarehouseStockInfoRow {
    pub product_id: Uuid,
    pub warehouse_id: Uuid,
    pub warehouse_name: String,
    pub available: Decimal,
}
