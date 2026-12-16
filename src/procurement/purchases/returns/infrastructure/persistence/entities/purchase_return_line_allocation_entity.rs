#[derive(Debug, laravel::db::FromRow)]
pub struct PurchaseReturnLineAllocationRow {
    pub id: uuid::Uuid,
    pub warehouse_id: uuid::Uuid,
    pub allocated: f64,
}
