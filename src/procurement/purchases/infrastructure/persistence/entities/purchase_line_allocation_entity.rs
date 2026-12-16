#[derive(Debug, laravel::db::FromRow)]
pub struct PurchaseLineAllocationRow {
    pub id: uuid::Uuid,
    pub warehouse_id: uuid::Uuid,
    pub quantity: f64,
}
