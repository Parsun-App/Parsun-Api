use uuid::Uuid;

use crate::features::procurement::purchases::domain::entity::purchase::Purchase;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::domain::valueobjects::purchase_id::PurchaseId;

#[allow(async_fn_in_trait)]
pub trait PurchaseRepository {
    async fn save(&self, purchase: &Purchase) -> Result<Purchase, PurchaseError>;
    async fn find_by_id(&self, id: PurchaseId) -> Result<Option<Purchase>, PurchaseError>;
    async fn find_all_with_filters(
        &self,
        date_from: Option<&str>,
        date_to: Option<&str>,
        supplier_id: Option<Uuid>,
        statuses: &[String],
        product_id: Option<Uuid>,
        category_id: Option<Uuid>,
        order_by: &str,
        order_dir: &str,
    ) -> Result<Vec<(Purchase, i64)>, PurchaseError>;
    async fn find_page_with_filters(
        &self,
        date_from: Option<&str>,
        date_to: Option<&str>,
        supplier_id: Option<Uuid>,
        statuses: &[String],
        search: Option<&str>,
        product_id: Option<Uuid>,
        category_id: Option<Uuid>,
        page: i64,
        size: i64,
        order_by: &str,
        order_dir: &str,
    ) -> Result<(Vec<(Purchase, i64)>, i64), PurchaseError>;
    async fn delete_by_id(&self, id: PurchaseId) -> Result<(), PurchaseError>;
    async fn get_next_sequence_for_year(&self, year: i32) -> Result<i32, PurchaseError>;
    async fn exists_by_supplier_id(&self, supplier_id: Uuid) -> Result<bool, PurchaseError>;
    async fn find_supplier_ids_with_purchases(&self, supplier_ids: &[Uuid]) -> Result<Vec<Uuid>, PurchaseError>;
}
