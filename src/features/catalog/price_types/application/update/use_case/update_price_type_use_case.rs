use laravel::str::Uuid;

use crate::features::catalog::price_types::application::dto::response::PriceTypeResponse;
use crate::features::catalog::price_types::application::exceptions::PriceTypeError;
use crate::features::catalog::price_types::application::mappers::PriceTypeMapper;
use crate::features::catalog::price_types::application::update::request::UpdatePriceTypeRequest;
use crate::features::catalog::price_types::domain::repository::PriceTypeRepository;
use crate::features::platform::auth::authorization::application::services::access_service;

pub struct UpdatePriceTypeUseCase<R: PriceTypeRepository> {
    repository: R,
}
impl<R: PriceTypeRepository> UpdatePriceTypeUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        request: UpdatePriceTypeRequest,
    ) -> Result<PriceTypeResponse, PriceTypeError> {
        self.execute_with_actor(id, request, None).await
    }

    pub async fn execute_with_actor(
        &self,
        id: Uuid,
        request: UpdatePriceTypeRequest,
        actor_id: Option<Uuid>,
    ) -> Result<PriceTypeResponse, PriceTypeError> {
        let mut price_type = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(PriceTypeError::NotFound(id))?;
        if let Some(actor_id) = actor_id {
            access_service::require_active_toggle_if_changed(actor_id, price_type.active(), request.active)
                .await
                .map_err(|error| PriceTypeError::Forbidden(error.to_string()))?;
        }
        price_type.update(
            request.name.as_deref().unwrap_or_default(),
            request.description.as_deref(),
            request.active,
        )?;
        if self.repository.exists_by_name_and_id_not(price_type.name(), id).await? {
            return Err(PriceTypeError::DuplicateName(price_type.name().to_owned()));
        }
        let saved = self.repository.save(&price_type).await?;
        Ok(PriceTypeMapper::to_response(&saved, true))
    }
}
