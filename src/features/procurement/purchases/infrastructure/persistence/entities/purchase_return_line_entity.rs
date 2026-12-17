#[derive(Debug, laravel::db::FromRow)]
pub struct PurchaseReturnLineJoinRow {
    pub line_id: uuid::Uuid,
    pub purchase_line_id: uuid::Uuid,
    pub product_id: uuid::Uuid,
    pub quantity: f64,
    pub unit_cost: f64,
    pub line_total: f64,
    pub allocation_id: Option<uuid::Uuid>,
    pub warehouse_id: Option<uuid::Uuid>,
    pub allocated: Option<f64>,
}
