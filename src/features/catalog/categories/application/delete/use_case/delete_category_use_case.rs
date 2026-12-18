use uuid::Uuid;

use crate::features::catalog::categories::application::exceptions::CategoryError;
use crate::features::catalog::categories::domain::repository::CategoryRepository;

pub struct DeleteCategoryUseCase<R: CategoryRepository> {
    repository: R,
}

impl<R: CategoryRepository> DeleteCategoryUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<(), CategoryError> {
        let mut category = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(CategoryError::NotFound(id))?;
        if self.repository.count_active_products(id).await? > 0 {
            return Err(CategoryError::HasActiveProducts(id));
        }
        category.deactivate();
        self.repository.save(&category).await?;
        Ok(())
    }
}
