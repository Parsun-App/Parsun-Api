use uuid::Uuid;

use crate::features::catalog::categories::application::dto::response::CategoryDetailResponse;
use crate::features::catalog::categories::application::exceptions::CategoryError;
use crate::features::catalog::categories::application::mappers::CategoryMapper;
use crate::features::catalog::categories::domain::repository::CategoryRepository;

pub struct GetCategoryUseCase<R: CategoryRepository> {
    repository: R,
}

impl<R: CategoryRepository> GetCategoryUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<CategoryDetailResponse, CategoryError> {
        let category = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(CategoryError::NotFound(id))?;
        let product_count = self.repository.count_active_products(id).await?;
        Ok(CategoryMapper::to_detail_response(&category, product_count))
    }
}
