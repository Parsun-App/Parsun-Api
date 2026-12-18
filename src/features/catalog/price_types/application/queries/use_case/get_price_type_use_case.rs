use uuid::Uuid;

use crate::features::catalog::price_types::application::dto::response::PriceTypeResponse;
use crate::features::catalog::price_types::application::exceptions::PriceTypeError;
use crate::features::catalog::price_types::application::mappers::PriceTypeMapper;
use crate::features::catalog::price_types::domain::repository::PriceTypeRepository;

pub struct GetPriceTypeUseCase<R: PriceTypeRepository> {
    repository: R,
}
impl<R: PriceTypeRepository> GetPriceTypeUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
    pub async fn execute(&self, id: Uuid) -> Result<PriceTypeResponse, PriceTypeError> {
        let price_type = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(PriceTypeError::NotFound(id))?;
        let in_use = self.repository.is_in_use(id).await?;
        Ok(PriceTypeMapper::to_response(&price_type, !in_use))
    }
}
