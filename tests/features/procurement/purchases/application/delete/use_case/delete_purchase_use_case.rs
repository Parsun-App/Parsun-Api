use std::sync::{Arc, Mutex};

use app::features::procurement::purchases::{
    application::delete::use_case::delete_purchase_use_case::DeletePurchaseUseCase,
    domain::{
        entity::{purchase::Purchase, purchase_line::PurchaseLine},
        exceptions::PurchaseError,
        repository::purchase_repository::PurchaseRepository,
        valueobjects::{payment_type::PaymentType, purchase_id::PurchaseId, purchase_number::PurchaseNumber},
    },
};
use uuid::Uuid;

#[derive(Clone, Default)]
struct FakePurchaseRepository(Arc<Mutex<Vec<Purchase>>>);

impl PurchaseRepository for FakePurchaseRepository {
    async fn save(&self, purchase: &Purchase) -> Result<Purchase, PurchaseError> {
        Ok(purchase.clone())
    }

    async fn find_by_id(&self, id: PurchaseId) -> Result<Option<Purchase>, PurchaseError> {
        Ok(self.0.lock().expect("lock").iter().find(|p| p.id() == id).cloned())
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

    async fn delete_by_id(&self, id: PurchaseId) -> Result<(), PurchaseError> {
        self.0.lock().expect("lock").retain(|p| p.id() != id);
        Ok(())
    }

    async fn get_next_sequence_for_year(&self, _year: i32) -> Result<i32, PurchaseError> {
        Ok(1)
    }

    async fn exists_by_supplier_id(&self, _supplier_id: Uuid) -> Result<bool, PurchaseError> {
        Ok(false)
    }

    async fn find_supplier_ids_with_purchases(&self, _supplier_ids: &[Uuid]) -> Result<Vec<Uuid>, PurchaseError> {
        Ok(Vec::new())
    }
}

fn purchase() -> Purchase {
    Purchase::create(
        PurchaseNumber::reconstitute("PUR-2026-00001".into()),
        Uuid::new_v4(),
        "Proveedor",
        "J-12345678-9",
        Uuid::new_v4(),
        "Gabriel",
        PaymentType::Credit,
        None,
        vec![PurchaseLine::create(Uuid::new_v4(), "Harina", "P-001", 1.0, 10.0, Vec::new()).expect("line")],
        Some("2026-12-01".into()),
        Some("2026-12-31".into()),
    )
    .expect("purchase")
}

#[tokio::test]
async fn deletes_draft_purchase_and_rejects_locked_or_missing() {
    let sample = purchase();
    let id = sample.id().value();
    let repository = FakePurchaseRepository(Arc::new(Mutex::new(vec![sample])));
    let use_case = DeletePurchaseUseCase::new(repository.clone());
    use_case.execute(id).await.expect("deleted");
    assert!(
        repository
            .find_by_id(PurchaseId::of(id))
            .await
            .expect("query")
            .is_none()
    );

    let mut sent = purchase();
    sent.mark_sent().expect("sent");
    let sent_id = sent.id().value();
    let use_case = DeletePurchaseUseCase::new(FakePurchaseRepository(Arc::new(Mutex::new(vec![sent]))));
    let error = use_case.execute(sent_id).await.expect_err("locked");
    assert!(matches!(error, PurchaseError::InvalidState(_)));

    let use_case = DeletePurchaseUseCase::new(FakePurchaseRepository::default());
    let error = use_case.execute(Uuid::new_v4()).await.expect_err("missing");
    assert!(matches!(error, PurchaseError::NotFound(_)));
}
