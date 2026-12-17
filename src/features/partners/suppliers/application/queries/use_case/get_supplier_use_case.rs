use uuid::Uuid;

use crate::features::partners::suppliers::application::dto::response::supplier_detail_response::SupplierDetailResponse;
use crate::features::partners::suppliers::application::mappers::supplier_mapper::SupplierMapper;
use crate::features::partners::suppliers::domain::entity::supplier::SupplierError;
use crate::features::partners::suppliers::domain::repository::supplier_repository::SupplierRepository;

pub struct GetSupplierUseCase<R: SupplierRepository> {
    repository: R,
}

impl<R: SupplierRepository> GetSupplierUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<SupplierDetailResponse, SupplierError> {
        let supplier = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| SupplierError::NotFound(format!("Supplier not found with id: {id}")))?;
        let deletable = !self.repository.has_purchases(id).await?;
        Ok(SupplierMapper::to_detail(&supplier, deletable))
    }
}
