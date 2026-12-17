use laravel::db;
use uuid::Uuid;

use crate::features::catalog::price_types::domain::entity::PriceType;

#[derive(Debug, Clone, db::FromRow)]
pub struct PriceTypeEntity {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub active: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl PriceTypeEntity {
    pub fn to_domain(&self) -> PriceType {
        PriceType::reconstitute(
            self.id,
            self.name.clone(),
            self.description.clone(),
            self.active,
            self.created_at.clone(),
            self.updated_at.clone(),
        )
    }
}
