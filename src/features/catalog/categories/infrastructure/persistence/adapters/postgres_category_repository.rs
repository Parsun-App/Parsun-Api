use uuid::Uuid;

use crate::features::catalog::categories::application::exceptions::CategoryError;
use crate::features::catalog::categories::domain::{entity::Category, repository::CategoryRepository};
use crate::features::catalog::categories::infrastructure::persistence::{
    entities::CategoryEntity, repositories::CategoryQueries,
};

#[derive(Clone, Default)]
pub struct PostgresCategoryRepository {
    queries: CategoryQueries,
}

impl PostgresCategoryRepository {
    pub fn new() -> Self {
        Self {
            queries: CategoryQueries::new(),
        }
    }
}

impl CategoryRepository for PostgresCategoryRepository {
    async fn exists_by_name(&self, name: &str) -> Result<bool, CategoryError> {
        self.queries.exists_by_name(name).await
    }

    async fn exists_by_name_and_id_not(&self, name: &str, exclude: Uuid) -> Result<bool, CategoryError> {
        self.queries.exists_by_name_and_id_not(name, exclude).await
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Category>, CategoryError> {
        Ok(self.queries.find_by_id(id).await?.map(|entity| entity.to_domain()))
    }

    async fn save(&self, category: &Category) -> Result<Category, CategoryError> {
        let entity: CategoryEntity = if self.queries.find_by_id(category.id()).await?.is_some() {
            self.queries.update(category).await?
        } else {
            self.queries.insert(category).await?
        };
        Ok(entity.to_domain())
    }

    async fn count_active_products(&self, id: Uuid) -> Result<i64, CategoryError> {
        self.queries.count_active_products(id).await
    }

    async fn find_all_with_filters(
        &self,
        search: Option<&str>,
        active: Option<bool>,
        delete_only: bool,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<(Category, bool)>, i64), CategoryError> {
        let (rows, total) = self
            .queries
            .find_all_with_filters(search, active, delete_only, page, size, order)
            .await?;
        let result = rows
            .into_iter()
            .map(|row| {
                let entity = CategoryEntity {
                    id: row.id,
                    name: row.name,
                    description: row.description,
                    active: row.active,
                    created_at: row.created_at,
                    updated_at: row.updated_at,
                };
                (entity.to_domain(), row.deletable)
            })
            .collect();
        Ok((result, total))
    }
}
