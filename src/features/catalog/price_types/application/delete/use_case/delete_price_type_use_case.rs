use uuid::Uuid;

use crate::features::catalog::price_types::application::exceptions::PriceTypeError;
use crate::features::catalog::price_types::domain::repository::PriceTypeRepository;

pub struct DeletePriceTypeUseCase<R: PriceTypeRepository> {
    repository: R,
}
impl<R: PriceTypeRepository> DeletePriceTypeUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
    pub async fn execute(&self, id: Uuid) -> Result<(), PriceTypeError> {
        if self.repository.find_by_id(id).await?.is_none() {
            return Err(PriceTypeError::NotFound(id));
        }
        if self.repository.is_in_use(id).await? {
            return Err(PriceTypeError::InUse(id));
        }
        self.repository.delete(id).await
    }
}
