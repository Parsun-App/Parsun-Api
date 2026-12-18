use crate::features::catalog::categories::application::create::request::CreateCategoryRequest;
use crate::features::catalog::categories::application::dto::response::CategoryDetailResponse;
use crate::features::catalog::categories::application::exceptions::CategoryError;
use crate::features::catalog::categories::application::mappers::CategoryMapper;
use crate::features::catalog::categories::domain::{entity::Category, repository::CategoryRepository};

pub struct CreateCategoryUseCase<R: CategoryRepository> {
    repository: R,
}

impl<R: CategoryRepository> CreateCategoryUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, request: CreateCategoryRequest) -> Result<CategoryDetailResponse, CategoryError> {
        let candidate = Category::create(
            request.name.as_deref().unwrap_or_default(),
            request.description.as_deref(),
        )?;
        if self.repository.exists_by_name(candidate.name()).await? {
            return Err(CategoryError::DuplicateName(candidate.name().to_owned()));
        }
        let saved = self.repository.save(&candidate).await?;
        Ok(CategoryMapper::to_detail_response(&saved, 0))
    }
}
