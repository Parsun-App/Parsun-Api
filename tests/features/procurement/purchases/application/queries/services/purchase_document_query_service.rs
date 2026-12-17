use std::sync::{Arc, Mutex};

use app::features::procurement::purchases::{
    application::{
        ports::inbound::{
            purchase_document_filter::PurchaseDocumentFilter, purchase_document_query::PurchaseDocumentQuery,
        },
        queries::services::purchase_document_query_service::PurchaseDocumentQueryService,
    },
    domain::{
        entity::{purchase::Purchase, purchase_line::PurchaseLine},
        exceptions::PurchaseError,
        repository::purchase_repository::PurchaseRepository,
        valueobjects::{payment_type::PaymentType, purchase_id::PurchaseId, purchase_number::PurchaseNumber},
    },
};
use uuid::Uuid;

#[derive(Clone, Default)]
struct FakeRepository {
    purchases: Arc<Mutex<Vec<Purchase>>>,
    last_statuses: Arc<Mutex<Vec<String>>>,
}

impl PurchaseRepository for FakeRepository {
    async fn save(&self, purchase: &Purchase) -> Result<Purchase, PurchaseError> {
        Ok(purchase.clone())
    }

    async fn find_by_id(&self, id: PurchaseId) -> Result<Option<Purchase>, PurchaseError> {
        Ok(self
            .purchases
            .lock()
            .expect("lock")
            .iter()
            .find(|p| p.id() == id)
            .cloned())
    }

    async fn find_all_with_filters(
        &self,
        _date_from: Option<&str>,
        _date_to: Option<&str>,
        _supplier_id: Option<Uuid>,
        statuses: &[String],
        _product_id: Option<Uuid>,
        _category_id: Option<Uuid>,
        _order_by: &str,
        _order_dir: &str,
    ) -> Result<Vec<(Purchase, i64)>, PurchaseError> {
        *self.last_statuses.lock().expect("lock") = statuses.to_vec();
        Ok(self
            .purchases
            .lock()
            .expect("lock")
            .iter()
            .cloned()
            .map(|purchase| (purchase, 1))
            .collect())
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
        Some("Notas".into()),
        vec![PurchaseLine::create(Uuid::new_v4(), "Harina", "P-001", 2.0, 10.0, Vec::new()).expect("line")],
        Some("2026-12-01".into()),
        Some("2026-12-31".into()),
    )
    .expect("purchase")
}

#[tokio::test]
async fn maps_snapshot_and_filtered_rows() {
    let mut sample = purchase();
    sample.register_return(5.0).expect("partial");
    let id = sample.id().value();
    let repository = FakeRepository {
        purchases: Arc::new(Mutex::new(vec![sample])),
        last_statuses: Arc::new(Mutex::new(Vec::new())),
    };
    let service = PurchaseDocumentQueryService::new(repository.clone());

    let snapshot = service.find(id).await.expect("snapshot");
    assert_eq!(snapshot.purchase_number, "PUR-2026-00001");
    assert_eq!(snapshot.status, "PARTIAL_RETURN");
    assert_eq!(snapshot.lines.len(), 1);
    assert_eq!(snapshot.lines[0].product_code, "P-001");
    assert_eq!(snapshot.lines[0].subtotal, 20.0);

    let error = service.find(Uuid::new_v4()).await.expect_err("missing");
    assert!(matches!(error, PurchaseError::NotFound(_)));

    let rows = service
        .find_all(PurchaseDocumentFilter {
            date_from: None,
            date_to: None,
            supplier_id: None,
            status: Some("ALL".into()),
            product_id: None,
            category_id: None,
        })
        .await
        .expect("rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, id);
    assert!(
        repository
            .last_statuses
            .lock()
            .expect("lock")
            .contains(&"CONFIRMED".to_owned())
    );
}
