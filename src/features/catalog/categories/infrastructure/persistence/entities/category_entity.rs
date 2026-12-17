use laravel::db;
use uuid::Uuid;

use crate::features::catalog::categories::domain::entity::Category;

#[derive(Debug, Clone, db::FromRow)]
pub struct CategoryEntity {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub active: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl CategoryEntity {
    pub fn to_domain(&self) -> Category {
        Category::reconstitute(
            self.id,
            self.name.clone(),
            self.description.clone(),
            self.active,
            self.created_at.clone(),
            self.updated_at.clone(),
        )
    }
}
