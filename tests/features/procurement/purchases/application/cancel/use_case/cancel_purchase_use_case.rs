use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use app::features::procurement::purchases::{
    application::{
        cancel::{
            request::cancel_purchase_request::CancelPurchaseRequest,
            use_case::cancel_purchase_use_case::CancelPurchaseUseCase,
        },
        ports::out::{
            inventory_gateway::{InventoryGateway, PurchaseStockCommand},
            purchase_payment_query::PurchasePaymentQuery,
            purchase_warehouse_gateway::{PurchaseWarehouseGateway, Stock, Warehouse},
        },
        services::purchase_detail_response_assembler::PurchaseDetailResponseAssembler,
    },
    domain::{
        entity::{purchase::Purchase, purchase_line::PurchaseLine, purchase_line_allocation::PurchaseLineAllocation},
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
        let mut purchases = self.0.lock().expect("lock");
        match purchases.iter_mut().find(|stored| stored.id() == purchase.id()) {
            Some(stored) => *stored = purchase.clone(),
            None => purchases.push(purchase.clone()),
        }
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

#[derive(Clone, Default)]
struct RecordingInventoryGateway(Arc<Mutex<Vec<String>>>);

impl InventoryGateway for RecordingInventoryGateway {
    async fn receive(&self, _command: &PurchaseStockCommand) -> Result<(), PurchaseError> {
        self.0.lock().expect("lock").push("receive".into());
        Ok(())
    }

    async fn reverse_receipt(&self, _command: &PurchaseStockCommand) -> Result<(), PurchaseError> {
        self.0.lock().expect("lock").push("reverse".into());
        Ok(())
    }
}

#[derive(Clone, Default)]
struct FakeWarehouseGateway(HashMap<Uuid, Warehouse>);

impl PurchaseWarehouseGateway for FakeWarehouseGateway {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Warehouse>, PurchaseError> {
        Ok(self.0.get(&id).cloned())
    }

    async fn active_warehouses(&self) -> Result<Vec<Warehouse>, PurchaseError> {
        Ok(self.0.values().cloned().collect())
    }

    async fn find_by_product_id(&self, _product_id: Uuid) -> Result<Vec<Stock>, PurchaseError> {
        Ok(Vec::new())
    }
}

#[derive(Clone, Default)]
struct FakePaymentQuery;

impl PurchasePaymentQuery for FakePaymentQuery {
    async fn find_paid_amount(&self, _purchase_id: Uuid) -> Result<f64, PurchaseError> {
        Ok(0.0)
    }
}

fn purchase(payment_type: PaymentType) -> Purchase {
    let allocation = PurchaseLineAllocation::create(Uuid::new_v4(), 2.0).expect("allocation");
    let line = PurchaseLine::create(Uuid::new_v4(), "Harina", "P-001", 2.0, 10.0, vec![allocation]).expect("line");
    Purchase::create(
        PurchaseNumber::reconstitute("PUR-2026-00001".into()),
        Uuid::new_v4(),
        "Proveedor",
        "J-12345678-9",
        Uuid::new_v4(),
        "Gabriel",
        payment_type,
        None,
        vec![line],
        Some("2026-12-01".into()),
        Some("2026-12-31".into()),
    )
    .expect("purchase")
}

fn assembler() -> PurchaseDetailResponseAssembler<FakeWarehouseGateway, FakePaymentQuery> {
    PurchaseDetailResponseAssembler::new(FakeWarehouseGateway::default(), FakePaymentQuery)
}

#[tokio::test]
async fn cancels_draft_without_reversing_stock() {
    let sample = purchase(PaymentType::Cash);
    let id = sample.id().value();
    let repository = FakePurchaseRepository(Arc::new(Mutex::new(vec![sample])));
    let inventory = RecordingInventoryGateway::default();
    let use_case = CancelPurchaseUseCase::new(repository.clone(), inventory.clone(), assembler());

    let response = use_case
        .execute(
            id,
            CancelPurchaseRequest {
                reason: Some("Motivo".into()),
            },
        )
        .await
        .expect("cancelled");
    assert_eq!(response.status, "CANCELLED");
    assert!(inventory.0.lock().expect("lock").is_empty());
    let stored = repository
        .find_by_id(PurchaseId::of(id))
        .await
        .expect("query")
        .expect("stored");
    assert_eq!(stored.cancelled_reason(), Some("Motivo"));
}

#[tokio::test]
async fn cancelling_confirmed_purchase_reverses_receipt() {
    let mut sample = purchase(PaymentType::Credit);
    sample.confirm().expect("confirmed");
    let id = sample.id().value();
    let repo = FakePurchaseRepository(Arc::new(Mutex::new(vec![sample])));
    let inventory = RecordingInventoryGateway::default();
    let use_case = CancelPurchaseUseCase::new(repo, inventory.clone(), assembler());

    let response = use_case
        .execute(
            id,
            CancelPurchaseRequest {
                reason: Some("Motivo".into()),
            },
        )
        .await
        .expect("cancelled");
    assert_eq!(response.status, "CANCELLED");
    assert_eq!(inventory.0.lock().expect("lock").as_slice(), &["reverse".to_owned()]);
}

#[tokio::test]
async fn rejects_missing_blank_reason_and_locked_state() {
    let sample = purchase(PaymentType::Cash);
    let id = sample.id().value();
    let use_case = CancelPurchaseUseCase::new(
        FakePurchaseRepository(Arc::new(Mutex::new(vec![sample]))),
        RecordingInventoryGateway::default(),
        assembler(),
    );
    let error = use_case
        .execute(
            id,
            CancelPurchaseRequest {
                reason: Some(" ".into()),
            },
        )
        .await
        .expect_err("blank");
    assert!(matches!(error, PurchaseError::Validation(_)));
    let error = use_case
        .execute(
            Uuid::new_v4(),
            CancelPurchaseRequest {
                reason: Some("Motivo".into()),
            },
        )
        .await
        .expect_err("missing");
    assert!(matches!(error, PurchaseError::NotFound(_)));

    let mut paid = purchase(PaymentType::Cash);
    paid.confirm().expect("confirm paid");
    let paid_id = paid.id().value();
    let use_case = CancelPurchaseUseCase::new(
        FakePurchaseRepository(Arc::new(Mutex::new(vec![paid]))),
        RecordingInventoryGateway::default(),
        assembler(),
    );
    let error = use_case
        .execute(
            paid_id,
            CancelPurchaseRequest {
                reason: Some("Motivo".into()),
            },
        )
        .await
        .expect_err("paid locked");
    assert!(matches!(error, PurchaseError::InvalidState(_)));
}
