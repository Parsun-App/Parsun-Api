use laravel::str::Uuid;

use crate::features::catalog::categories::application::dto::response::CategoryDetailResponse;
use crate::features::catalog::categories::application::exceptions::CategoryError;
use crate::features::catalog::categories::application::mappers::CategoryMapper;
use crate::features::catalog::categories::application::update::request::UpdateCategoryRequest;
use crate::features::catalog::categories::domain::repository::CategoryRepository;
use crate::features::platform::auth::authorization::application::services::access_service;

pub struct UpdateCategoryUseCase<R: CategoryRepository> {
    repository: R,
}

impl<R: CategoryRepository> UpdateCategoryUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        request: UpdateCategoryRequest,
    ) -> Result<CategoryDetailResponse, CategoryError> {
        self.execute_with_actor(id, request, None).await
    }

    pub async fn execute_with_actor(
        &self,
        id: Uuid,
        request: UpdateCategoryRequest,
        actor_id: Option<Uuid>,
    ) -> Result<CategoryDetailResponse, CategoryError> {
        let mut category = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(CategoryError::NotFound(id))?;
        if let Some(actor_id) = actor_id {
            access_service::require_active_toggle_if_changed(actor_id, category.active(), request.active)
                .await
                .map_err(|error| CategoryError::Forbidden(error.to_string()))?;
        }
        category.update(
            request.name.as_deref().unwrap_or_default(),
            request.description.as_deref(),
            request.active,
        )?;
        if self.repository.exists_by_name_and_id_not(category.name(), id).await? {
            return Err(CategoryError::DuplicateName(category.name().to_owned()));
        }
        let saved = self.repository.save(&category).await?;
        Ok(CategoryMapper::to_detail_response(&saved, 0))
    }
}
