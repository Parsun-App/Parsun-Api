use serde::Serialize;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::domain::entity::stock_movement::StockMovement;
use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use crate::features::inventory::warehouses::stock::domain::valueobjects::reference_type::ReferenceType;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockMovementResponse {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub warehouse_name: Option<String>,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub category_name: Option<String>,
    pub movement_type: MovementType,
    pub quantity: f64,
    pub previous_stock: f64,
    pub new_stock: f64,
    pub origin_movement_id: Option<Uuid>,
    pub transfer_batch_id: Option<String>,
    pub reference_type: Option<ReferenceType>,
    pub reference_id: Option<Uuid>,
    pub reference_number: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
}

impl StockMovementResponse {
    pub fn from_movement(
        movement: &StockMovement,
        warehouse_name: Option<String>,
        product_code: String,
        product_name: String,
        category_name: Option<String>,
    ) -> Self {
        Self {
            id: movement.id(),
            warehouse_id: movement.warehouse_id(),
            warehouse_name,
            product_id: movement.product_id(),
            product_code,
            product_name,
            category_name,
            movement_type: movement.movement_type(),
            quantity: movement.quantity().to_f64().unwrap_or(0.0),
            previous_stock: movement.previous_stock().to_f64().unwrap_or(0.0),
            new_stock: movement.new_stock().to_f64().unwrap_or(0.0),
            origin_movement_id: movement.origin_movement_id(),
            transfer_batch_id: movement.transfer_batch_id().map(str::to_owned),
            reference_type: movement.reference_type(),
            reference_id: movement.reference_id(),
            reference_number: movement.reference_number().map(str::to_owned),
            notes: movement.notes().map(str::to_owned),
            created_at: movement.created_at().to_owned(),
        }
    }
}
