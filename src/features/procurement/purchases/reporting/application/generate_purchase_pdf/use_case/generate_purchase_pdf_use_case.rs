use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[allow(async_fn_in_trait)]
pub trait GeneratePurchasePdfUseCase {
    async fn execute(&self, id: Uuid) -> Result<Vec<u8>, PurchaseError>;
}
