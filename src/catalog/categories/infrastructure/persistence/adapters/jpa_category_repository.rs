use uuid::Uuid;

use crate::catalog::categories::application::exceptions::CategoryError;
use crate::catalog::categories::domain::{entity::Category, repository::CategoryRepository};
use crate::catalog::categories::infrastructure::persistence::{
    entities::CategoryEntity,
    repositories::SpringDataCategoryRepository,
};

#[derive(Clone, Default)]
pub struct JpaCategoryRepository {
    spring_data_repository: SpringDataCategoryRepository,
}

impl JpaCategoryRepository {
    pub fn new() -> Self {
        Self { spring_data_repository: SpringDataCategoryRepository::new() }
    }
}

impl CategoryRepository for JpaCategoryRepository {
    async fn exists_by_name(&self, name: &str) -> Result<bool, CategoryError> {
        self.spring_data_repository.exists_by_name(name).await
    }

    async fn exists_by_name_and_id_not(&self, name: &str, exclude: Uuid) -> Result<bool, CategoryError> {
        self.spring_data_repository.exists_by_name_and_id_not(name, exclude).await
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Category>, CategoryError> {
        Ok(self.spring_data_repository.find_by_id(id).await?.map(|entity| entity.to_domain()))
    }

    async fn save(&self, category: &Category) -> Result<Category, CategoryError> {
        let entity: CategoryEntity = if self.spring_data_repository.find_by_id(category.id()).await?.is_some() {
            self.spring_data_repository.update(category).await?
        } else {
            self.spring_data_repository.insert(category).await?
        };
        Ok(entity.to_domain())
    }

    async fn count_active_products(&self, id: Uuid) -> Result<i64, CategoryError> {
        self.spring_data_repository.count_active_products(id).await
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
        let (rows, total) = self.spring_data_repository
            .find_all_with_filters(search, active, delete_only, page, size, order).await?;
        let result = rows.into_iter().map(|row| {
            let entity = CategoryEntity {
                id: row.id,
                name: row.name,
                description: row.description,
                active: row.active,
                created_at: row.created_at,
                updated_at: row.updated_at,
            };
            (entity.to_domain(), row.deletable)
        }).collect();
        Ok((result, total))
    }
}
