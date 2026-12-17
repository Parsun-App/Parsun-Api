use laravel::db;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::domain::entity::warehouse_stock::WarehouseStock;

#[derive(Debug, Clone, db::FromRow)]
pub struct WarehouseStockEntity {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub quantity: Decimal,
    pub reserved: Decimal,
    pub minimum_stock: Decimal,
    pub last_movement_at: String,
    pub updated_at: String,
}

impl WarehouseStockEntity {
    pub fn into_domain(self) -> WarehouseStock {
        WarehouseStock::reconstitute(
            self.id,
            self.warehouse_id,
            self.product_id,
            self.quantity,
            self.reserved,
            self.minimum_stock,
            self.last_movement_at,
            self.updated_at,
        )
    }
}
