use laravel::db;
use uuid::Uuid;

use crate::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;

#[derive(Debug, Clone, db::FromRow)]
pub struct WarehouseEntity {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub address: Option<String>,
    pub state: Option<String>,
    pub municipality: Option<String>,
    pub postal_code: Option<String>,
    pub active: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl WarehouseEntity {
    pub fn into_domain(self) -> Warehouse {
        Warehouse::reconstitute(
            self.id,
            self.code,
            self.name,
            self.address,
            self.state,
            self.municipality,
            self.postal_code,
            self.active,
            self.created_at,
            self.updated_at,
        )
    }
}
