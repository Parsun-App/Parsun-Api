use crate::features::catalog::price_types::application::create::request::CreatePriceTypeRequest;
use crate::features::catalog::price_types::application::dto::response::PriceTypeResponse;
use crate::features::catalog::price_types::application::exceptions::PriceTypeError;
use crate::features::catalog::price_types::application::mappers::PriceTypeMapper;
use crate::features::catalog::price_types::domain::{entity::PriceType, repository::PriceTypeRepository};

pub struct CreatePriceTypeUseCase<R: PriceTypeRepository> {
    repository: R,
}
impl<R: PriceTypeRepository> CreatePriceTypeUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
    pub async fn execute(&self, request: CreatePriceTypeRequest) -> Result<PriceTypeResponse, PriceTypeError> {
        let candidate = PriceType::create(
            request.name.as_deref().unwrap_or_default(),
            request.description.as_deref(),
        )?;
        if self.repository.exists_by_name(candidate.name()).await? {
            return Err(PriceTypeError::DuplicateName(candidate.name().to_owned()));
        }
        let saved = self.repository.save(&candidate).await?;
        Ok(PriceTypeMapper::to_response(&saved, true))
    }
}
