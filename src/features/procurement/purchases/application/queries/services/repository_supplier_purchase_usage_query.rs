use uuid::Uuid;

use crate::features::procurement::purchases::application::ports::inbound::supplier_purchase_usage_query::SupplierPurchaseUsageQuery;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::domain::repository::purchase_repository::PurchaseRepository;

pub struct RepositorySupplierPurchaseUsageQuery<R> {
    purchases: R,
}

impl<R: PurchaseRepository> RepositorySupplierPurchaseUsageQuery<R> {
    pub fn new(purchases: R) -> Self {
        Self { purchases }
    }
}

impl<R: PurchaseRepository> SupplierPurchaseUsageQuery for RepositorySupplierPurchaseUsageQuery<R> {
    async fn has_purchases(&self, supplier_id: Uuid) -> Result<bool, PurchaseError> {
        self.purchases.exists_by_supplier_id(supplier_id).await
    }

    async fn find_supplier_ids_with_purchases(
        &self,
        supplier_ids: &[Uuid],
    ) -> Result<Vec<Uuid>, PurchaseError> {
        if supplier_ids.is_empty() {
            return Ok(Vec::new());
        }
        self.purchases.find_supplier_ids_with_purchases(supplier_ids).await
    }
}
