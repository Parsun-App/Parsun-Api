use laravel::db;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::domain::entity::stock_movement::StockMovement;
use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use crate::features::inventory::warehouses::stock::domain::valueobjects::reference_type::ReferenceType;

#[derive(Debug, Clone, db::FromRow)]
pub struct StockMovementEntity {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub movement_type: String,
    pub quantity: Decimal,
    pub previous_stock: Decimal,
    pub new_stock: Decimal,
    pub origin_movement_id: Option<Uuid>,
    pub transfer_batch_id: Option<String>,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub reference_number: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
}

impl StockMovementEntity {
    pub fn into_domain(self) -> StockMovement {
        StockMovement::reconstitute(
            self.id,
            self.warehouse_id,
            self.product_id,
            MovementType::parse(&self.movement_type).unwrap_or(MovementType::Entry),
            self.quantity,
            self.previous_stock,
            self.new_stock,
            self.origin_movement_id,
            self.transfer_batch_id,
            self.reference_type.as_deref().and_then(ReferenceType::parse),
            self.reference_id,
            self.reference_number,
            self.notes,
            self.created_at,
        )
    }
}
