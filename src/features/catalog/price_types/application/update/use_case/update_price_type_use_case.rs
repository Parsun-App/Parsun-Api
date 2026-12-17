use uuid::Uuid;

use crate::features::catalog::price_types::application::dto::response::PriceTypeResponse;
use crate::features::catalog::price_types::application::exceptions::PriceTypeError;
use crate::features::catalog::price_types::application::mappers::PriceTypeMapper;
use crate::features::catalog::price_types::application::update::request::UpdatePriceTypeRequest;
use crate::features::catalog::price_types::domain::repository::PriceTypeRepository;

pub struct UpdatePriceTypeUseCase<R: PriceTypeRepository> { repository: R }
impl<R: PriceTypeRepository> UpdatePriceTypeUseCase<R> {
    pub fn new(repository: R) -> Self { Self { repository } }
    pub async fn execute(&self, id: Uuid, request: UpdatePriceTypeRequest) -> Result<PriceTypeResponse, PriceTypeError> {
        let mut price_type = self.repository.find_by_id(id).await?.ok_or(PriceTypeError::NotFound(id))?;
        price_type.update(request.name.as_deref().unwrap_or_default(), request.description.as_deref(), request.active)?;
        if self.repository.exists_by_name_and_id_not(price_type.name(), id).await? {
            return Err(PriceTypeError::DuplicateName(price_type.name().to_owned()));
        }
        let saved = self.repository.save(&price_type).await?;
        Ok(PriceTypeMapper::to_response(&saved, true))
    }
}
