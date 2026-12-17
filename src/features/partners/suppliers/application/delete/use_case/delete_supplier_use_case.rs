use uuid::Uuid;

use crate::features::partners::suppliers::domain::entity::supplier::SupplierError;
use crate::features::partners::suppliers::domain::repository::supplier_repository::SupplierRepository;

pub struct DeleteSupplierUseCase<R: SupplierRepository> {
    repository: R,
}

impl<R: SupplierRepository> DeleteSupplierUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<(), SupplierError> {
        if !self.repository.exists_by_id(id).await? {
            return Err(SupplierError::NotFound(format!(
                "Supplier not found with id: {id}"
            )));
        }
        if self.repository.has_purchases(id).await? {
            return Err(SupplierError::HasAssociatedRecords(id.to_string()));
        }
        self.repository.delete(id).await
    }
}
