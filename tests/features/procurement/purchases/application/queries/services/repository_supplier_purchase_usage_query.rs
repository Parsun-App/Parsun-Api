use app::features::procurement::purchases::{
    application::{
        ports::inbound::supplier_purchase_usage_query::SupplierPurchaseUsageQuery,
        queries::services::repository_supplier_purchase_usage_query::RepositorySupplierPurchaseUsageQuery,
    },
    domain::{
        entity::purchase::Purchase, exceptions::PurchaseError, repository::purchase_repository::PurchaseRepository,
        valueobjects::purchase_id::PurchaseId,
    },
};
use uuid::Uuid;

#[derive(Clone, Default)]
struct FakeRepository {
    supplier_ids: Vec<Uuid>,
}

impl PurchaseRepository for FakeRepository {
    async fn save(&self, purchase: &Purchase) -> Result<Purchase, PurchaseError> {
        Ok(purchase.clone())
    }

    async fn find_by_id(&self, _id: PurchaseId) -> Result<Option<Purchase>, PurchaseError> {
        Ok(None)
    }

    async fn find_all_with_filters(
        &self,
        _date_from: Option<&str>,
        _date_to: Option<&str>,
        _supplier_id: Option<Uuid>,
        _statuses: &[String],
        _product_id: Option<Uuid>,
        _category_id: Option<Uuid>,
        _order_by: &str,
        _order_dir: &str,
    ) -> Result<Vec<(Purchase, i64)>, PurchaseError> {
        Ok(Vec::new())
    }

    async fn find_page_with_filters(
        &self,
        _date_from: Option<&str>,
        _date_to: Option<&str>,
        _supplier_id: Option<Uuid>,
        _statuses: &[String],
        _search: Option<&str>,
        _product_id: Option<Uuid>,
        _category_id: Option<Uuid>,
        _page: i64,
        _size: i64,
        _order_by: &str,
        _order_dir: &str,
    ) -> Result<(Vec<(Purchase, i64)>, i64), PurchaseError> {
        Ok((Vec::new(), 0))
    }

    async fn delete_by_id(&self, _id: PurchaseId) -> Result<(), PurchaseError> {
        Ok(())
    }

    async fn get_next_sequence_for_year(&self, _year: i32) -> Result<i32, PurchaseError> {
        Ok(1)
    }

    async fn exists_by_supplier_id(&self, supplier_id: Uuid) -> Result<bool, PurchaseError> {
        Ok(self.supplier_ids.contains(&supplier_id))
    }

    async fn find_supplier_ids_with_purchases(&self, supplier_ids: &[Uuid]) -> Result<Vec<Uuid>, PurchaseError> {
        Ok(supplier_ids
            .iter()
            .copied()
            .filter(|id| self.supplier_ids.contains(id))
            .collect())
    }
}

#[tokio::test]
async fn delegates_supplier_usage_queries_and_short_circuits_empty_lists() {
    let supplier_id = Uuid::new_v4();
    let other = Uuid::new_v4();
    let query = RepositorySupplierPurchaseUsageQuery::new(FakeRepository {
        supplier_ids: vec![supplier_id],
    });

    assert!(query.has_purchases(supplier_id).await.expect("has"));
    assert!(!query.has_purchases(other).await.expect("has"));
    assert!(
        query
            .find_supplier_ids_with_purchases(&[])
            .await
            .expect("empty")
            .is_empty()
    );
    assert_eq!(
        query
            .find_supplier_ids_with_purchases(&[supplier_id, other])
            .await
            .expect("filtered"),
        vec![supplier_id]
    );
}
