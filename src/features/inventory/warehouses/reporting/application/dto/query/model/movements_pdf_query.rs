use uuid::Uuid;

use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;

#[derive(Debug, Clone)]
pub struct MovementsPdfQuery {
    pub warehouse_ids: Vec<Uuid>,
    pub product_id: Option<Uuid>,
    pub category_ids: Vec<Uuid>,
    pub movement_types: Vec<MovementType>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}
