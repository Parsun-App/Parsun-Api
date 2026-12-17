use uuid::Uuid;

use crate::features::catalog::categories::application::dto::response::CategoryDetailResponse;
use crate::features::catalog::categories::application::exceptions::CategoryError;
use crate::features::catalog::categories::application::mappers::CategoryMapper;
use crate::features::catalog::categories::application::update::request::UpdateCategoryRequest;
use crate::features::catalog::categories::domain::repository::CategoryRepository;

pub struct UpdateCategoryUseCase<R: CategoryRepository> {
    repository: R,
}

impl<R: CategoryRepository> UpdateCategoryUseCase<R> {
    pub fn new(repository: R) -> Self { Self { repository } }

    pub async fn execute(&self, id: Uuid, request: UpdateCategoryRequest) -> Result<CategoryDetailResponse, CategoryError> {
        let mut category = self.repository.find_by_id(id).await?.ok_or(CategoryError::NotFound(id))?;
        category.update(request.name.as_deref().unwrap_or_default(), request.description.as_deref(), request.active)?;
        if self.repository.exists_by_name_and_id_not(category.name(), id).await? {
            return Err(CategoryError::DuplicateName(category.name().to_owned()));
        }
        let saved = self.repository.save(&category).await?;
        Ok(CategoryMapper::to_detail_response(&saved, 0))
    }
}
