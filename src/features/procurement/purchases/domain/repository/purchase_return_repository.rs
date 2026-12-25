use uuid::Uuid;

use crate::features::procurement::purchases::domain::entity::purchase_return::PurchaseReturn;
use crate::features::procurement::purchases::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;
use crate::features::procurement::purchases::domain::valueobjects::purchase_return_id::PurchaseReturnId;

#[allow(async_fn_in_trait)]
pub trait PurchaseReturnRepository {
    async fn save(&self, purchase_return: &PurchaseReturn) -> Result<PurchaseReturn, PurchaseReturnError>;
    async fn find_by_id(&self, id: PurchaseReturnId) -> Result<Option<PurchaseReturn>, PurchaseReturnError>;
    async fn find_by_purchase_id(&self, purchase_id: Uuid) -> Result<Vec<PurchaseReturn>, PurchaseReturnError>;
    #[allow(clippy::too_many_arguments)]
    async fn find_page_with_filters(
        &self,
        date_from: Option<&str>,
        date_to: Option<&str>,
        supplier_id: Option<Uuid>,
        purchase_id: Option<Uuid>,
        search: Option<&str>,
        return_type: Option<&str>,
        page: i64,
        size: i64,
        order_by: &str,
        order_dir: &str,
    ) -> Result<(Vec<(PurchaseReturn, i64)>, i64), PurchaseReturnError>;
    async fn delete(&self, id: PurchaseReturnId) -> Result<(), PurchaseReturnError>;
    async fn cancel(&self, id: PurchaseReturnId, reason: &str, cancelled_by: Uuid) -> Result<(), PurchaseReturnError>;
    async fn get_next_sequence_for_year(&self, year: i32) -> Result<i32, PurchaseReturnError>;
    async fn count_by_purchase_return_number(&self, return_number: &str) -> Result<i64, PurchaseReturnError>;
}
