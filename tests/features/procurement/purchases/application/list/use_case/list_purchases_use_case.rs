use std::sync::{Arc, Mutex};

use app::features::procurement::purchases::{
    application::list::use_case::list_purchases_use_case::{
        ListPurchasesUseCase, default_statuses, normalize_statuses,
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
struct FakePurchaseRepository {
    purchases: Arc<Mutex<Vec<Purchase>>>,
    last_statuses: Arc<Mutex<Vec<String>>>,
}

impl PurchaseRepository for FakePurchaseRepository {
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
            .map(|purchase| (purchase.clone(), purchase.lines().len() as i64))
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

fn purchase(status_note: Option<&str>) -> Purchase {
    let mut purchase = Purchase::create(
        PurchaseNumber::reconstitute("PUR-2026-00001".into()),
        Uuid::new_v4(),
        "Proveedor",
        "J-12345678-9",
        Uuid::new_v4(),
        "Gabriel",
        PaymentType::Credit,
        status_note.map(str::to_owned),
        vec![PurchaseLine::create(Uuid::new_v4(), "Harina", "P-001", 1.0, 10.0, Vec::new()).expect("line")],
        Some("2026-12-01".into()),
        Some("2026-12-31".into()),
    )
    .expect("purchase");
    purchase.register_return(5.0).expect("partial return");
    purchase
}

#[test]
fn normalizes_status_lists_for_defaults_all_and_filters() {
    let defaults = default_statuses();
    assert!(!defaults.iter().any(|status| status == "CONFIRMED"));
    assert!(defaults.iter().any(|status| status == "DRAFT"));

    assert_eq!(normalize_statuses(None), defaults);
    assert_eq!(normalize_statuses(Some("  ")), defaults);
    assert!(normalize_statuses(Some("ALL")).contains(&"CONFIRMED".to_owned()));
    assert_eq!(
        normalize_statuses(Some("DRAFT, INVALID, DRAFT")),
        vec!["DRAFT".to_owned()]
    );
    assert_eq!(normalize_statuses(Some("INVALID")), defaults);
}

#[tokio::test]
async fn execute_page_filters_actions_and_paginates() {
    let repository = FakePurchaseRepository {
        purchases: Arc::new(Mutex::new(vec![purchase(Some("Buscar"))])),
        last_statuses: Arc::new(Mutex::new(Vec::new())),
    };
    let use_case = ListPurchasesUseCase::new(repository.clone());

    let page = use_case
        .execute_page(
            None,
            None,
            None,
            Some("PARTIAL_RETURN".into()),
            None,
            None,
            Some("PUR".into()),
            0,
            10,
            "createdAt".into(),
            "desc".into(),
            Some("EDIT".into()),
        )
        .await
        .expect("page");
    assert_eq!(page.total_elements, 0);

    let page = use_case
        .execute_page(
            None,
            None,
            None,
            Some("DRAFT".into()),
            None,
            None,
            Some("PUR".into()),
            0,
            10,
            "createdAt".into(),
            "desc".into(),
            Some("CANCEL".into()),
        )
        .await
        .expect("page");
    assert_eq!(page.total_elements, 1);

    let page = use_case
        .execute_page(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            0,
            10,
            "createdAt".into(),
            "desc".into(),
            Some("EDIT".into()),
        )
        .await
        .expect("page");
    assert_eq!(page.total_elements, 1);
    assert_eq!(
        repository.last_statuses.lock().expect("lock").as_slice(),
        &["DRAFT".to_owned()]
    );

    let error = use_case
        .execute_page(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            0,
            10,
            "createdAt".into(),
            "desc".into(),
            Some("UNKNOWN".into()),
        )
        .await
        .expect_err("invalid action");
    assert!(matches!(error, PurchaseError::Validation(_)));
}
