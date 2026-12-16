use laravel::db;
use uuid::Uuid;

#[derive(Debug, Clone, db::FromRow)]
pub struct MovementsReportProjection {
    pub movement_id: Uuid,
    pub warehouse_name: String,
    pub product_name: String,
    pub sku: String,
    pub movement_type: String,
    pub quantity: f64,
    pub previous_stock: f64,
    pub new_stock: f64,
    pub base_unit: String,
    pub notes: Option<String>,
    pub created_at: String,
}
