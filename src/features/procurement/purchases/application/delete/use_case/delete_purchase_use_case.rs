use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::domain::repository::purchase_repository::PurchaseRepository;
use crate::features::procurement::purchases::domain::valueobjects::purchase_id::PurchaseId;

pub struct DeletePurchaseUseCase<R> {
    purchase_repository: R,
}

impl<R: PurchaseRepository> DeletePurchaseUseCase<R> {
    pub fn new(purchase_repository: R) -> Self {
        Self { purchase_repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<(), PurchaseError> {
        let purchase = self
            .purchase_repository
            .find_by_id(PurchaseId::of(id))
            .await?
            .ok_or(PurchaseError::NotFound(id))?;
        purchase.delete()?;
        self.purchase_repository.delete_by_id(PurchaseId::of(id)).await
    }
}
