use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use app::features::procurement::purchases::{
    application::{
        confirm::use_case::confirm_purchase_use_case::ConfirmPurchaseUseCase,
        ports::out::{
            inventory_gateway::{InventoryGateway, PurchaseStockCommand},
            purchase_actor_gateway::{ActorEntry, PurchaseActorGateway},
            purchase_payment_query::PurchasePaymentQuery,
            purchase_supplier_gateway::{PurchaseSupplierGateway, SupplierEntry},
            purchase_warehouse_gateway::{PurchaseWarehouseGateway, Stock, Warehouse},
            supplier_credit_gateway::SupplierCreditGateway,
        },
        services::purchase_detail_response_assembler::PurchaseDetailResponseAssembler,
    },
    domain::{
        entity::{
            purchase::Purchase, purchase_line::PurchaseLine, purchase_line_allocation::PurchaseLineAllocation,
            purchase_return::PurchaseReturn,
        },
        exceptions::{PurchaseError, purchase_return_not_found_exception::PurchaseReturnError},
        repository::{purchase_repository::PurchaseRepository, purchase_return_repository::PurchaseReturnRepository},
        valueobjects::{
            payment_type::PaymentType, purchase_id::PurchaseId, purchase_number::PurchaseNumber,
            purchase_return_id::PurchaseReturnId,
        },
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
struct RecordingInventoryGateway(Arc<Mutex<Vec<f64>>>);

impl InventoryGateway for RecordingInventoryGateway {
    async fn receive(&self, command: &PurchaseStockCommand) -> Result<(), PurchaseError> {
        for allocation in &command.allocations {
            self.0.lock().expect("lock").push(allocation.quantity);
        }
        Ok(())
    }

    async fn reverse_receipt(&self, _command: &PurchaseStockCommand) -> Result<(), PurchaseError> {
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

#[derive(Clone)]
struct FakeSupplierCredit(bool);

impl SupplierCreditGateway for FakeSupplierCredit {
    async fn is_credit_available(&self, _supplier_id: Uuid, _amount: f64) -> Result<bool, PurchaseError> {
        Ok(self.0)
    }

    async fn get_available_credit(&self, _supplier_id: Uuid) -> Result<f64, PurchaseError> {
        Ok(0.0)
    }

    async fn get_total_debt(&self, _supplier_id: Uuid) -> Result<f64, PurchaseError> {
        Ok(0.0)
    }

    async fn has_overdue_purchases(&self, _supplier_id: Uuid) -> Result<bool, PurchaseError> {
        Ok(false)
    }
}

#[derive(Clone)]
struct FakeActorGateway {
    matches: bool,
}

impl PurchaseActorGateway for FakeActorGateway {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ActorEntry>, PurchaseError> {
        Ok(Some(ActorEntry {
            id,
            name: "Gabriel".into(),
        }))
    }

    async fn matches_password(&self, _id: Uuid, _password: &str) -> Result<bool, PurchaseError> {
        Ok(self.matches)
    }
}

#[derive(Clone)]
struct UnusedSupplierGateway;

impl PurchaseSupplierGateway for UnusedSupplierGateway {
    async fn find_by_id(&self, _id: Uuid) -> Result<Option<SupplierEntry>, PurchaseError> {
        Ok(None)
    }

    async fn credit_days(&self, _id: Uuid) -> Result<i32, PurchaseError> {
        Ok(0)
    }

    async fn find_by_ids(&self, _ids: &[Uuid]) -> Result<Vec<SupplierEntry>, PurchaseError> {
        Ok(Vec::new())
    }
}

#[derive(Clone, Default)]
struct FakeReturnRepository(Vec<PurchaseReturn>);

impl PurchaseReturnRepository for FakeReturnRepository {
    async fn save(&self, purchase_return: &PurchaseReturn) -> Result<PurchaseReturn, PurchaseReturnError> {
        Ok(purchase_return.clone())
    }

    async fn find_by_id(&self, _id: PurchaseReturnId) -> Result<Option<PurchaseReturn>, PurchaseReturnError> {
        Ok(None)
    }

    async fn find_by_purchase_id(&self, _purchase_id: Uuid) -> Result<Vec<PurchaseReturn>, PurchaseReturnError> {
        Ok(self.0.clone())
    }

    async fn find_page_with_filters(
        &self,
        _date_from: Option<&str>,
        _date_to: Option<&str>,
        _supplier_id: Option<Uuid>,
        _purchase_id: Option<Uuid>,
        _search: Option<&str>,
        _return_type: Option<&str>,
        _page: i64,
        _size: i64,
        _order_by: &str,
        _order_dir: &str,
    ) -> Result<(Vec<(PurchaseReturn, i64)>, i64), PurchaseReturnError> {
        Ok((Vec::new(), 0))
    }

    async fn cancel(
        &self,
        _id: PurchaseReturnId,
        _reason: &str,
        _cancelled_by: Uuid,
    ) -> Result<(), PurchaseReturnError> {
        Ok(())
    }

    async fn delete(&self, _id: PurchaseReturnId) -> Result<(), PurchaseReturnError> {
        Ok(())
    }

    async fn get_next_sequence_for_year(&self, _year: i32) -> Result<i32, PurchaseReturnError> {
        Ok(1)
    }

    async fn count_by_purchase_return_number(&self, _return_number: &str) -> Result<i64, PurchaseReturnError> {
        Ok(0)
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

type TestUseCase = ConfirmPurchaseUseCase<
    FakePurchaseRepository,
    RecordingInventoryGateway,
    FakeWarehouseGateway,
    FakePaymentQuery,
    FakeSupplierCredit,
    FakeActorGateway,
    FakeReturnRepository,
>;

fn build_use_case(
    purchases: Vec<Purchase>,
    inventory: RecordingInventoryGateway,
    credit_available: bool,
    password_matches: bool,
) -> (TestUseCase, FakePurchaseRepository) {
    let repository = FakePurchaseRepository(Arc::new(Mutex::new(purchases)));
    let assembler = PurchaseDetailResponseAssembler::new(FakeWarehouseGateway::default(), FakePaymentQuery);
    (
        ConfirmPurchaseUseCase::new(
            repository.clone(),
            inventory,
            assembler,
            FakeSupplierCredit(credit_available),
            FakeActorGateway {
                matches: password_matches,
            },
            FakeReturnRepository::default(),
        ),
        repository,
    )
}

#[tokio::test]
async fn confirms_cash_purchase_and_receives_stock() {
    let sample = purchase(PaymentType::Cash);
    let id = sample.id().value();
    let inventory = RecordingInventoryGateway::default();
    let (use_case, _) = build_use_case(vec![sample], inventory.clone(), false, false);

    let response = use_case.execute(id, None, Some(Uuid::new_v4())).await.expect("confirm");
    assert_eq!(response.status, "PAID");
    assert_eq!(inventory.0.lock().expect("lock").as_slice(), &[2.0]);
}

#[tokio::test]
async fn confirms_credit_purchase_when_credit_available_without_password() {
    let sample = purchase(PaymentType::Credit);
    let id = sample.id().value();
    let inventory = RecordingInventoryGateway::default();
    let (use_case, _) = build_use_case(vec![sample], inventory.clone(), true, false);

    let response = use_case.execute(id, None, None).await.expect("confirm");
    assert_eq!(response.status, "CONFIRMED");
    assert_eq!(inventory.0.lock().expect("lock").as_slice(), &[2.0]);
}

#[tokio::test]
async fn credit_exceeded_requires_valid_confirmation_password() {
    let sample = purchase(PaymentType::Credit);
    let id = sample.id().value();
    let inventory = RecordingInventoryGateway::default();
    let (use_case, repository) = build_use_case(vec![sample], inventory.clone(), false, false);

    let error = use_case
        .execute(id, None, Some(Uuid::new_v4()))
        .await
        .expect_err("missing password");
    assert!(matches!(error, PurchaseError::Validation(_)));
    let error = use_case
        .execute(id, Some("bad".into()), Some(Uuid::new_v4()))
        .await
        .expect_err("wrong password");
    assert!(matches!(error, PurchaseError::Validation(_)));
    let error = use_case
        .execute(id, Some("secret".into()), None)
        .await
        .expect_err("missing user");
    assert!(matches!(error, PurchaseError::Validation(_)));
    assert!(inventory.0.lock().expect("lock").is_empty());
    assert_eq!(
        repository
            .find_by_id(PurchaseId::of(id))
            .await
            .expect("query")
            .expect("stored")
            .status()
            .as_str(),
        "DRAFT"
    );
}

#[tokio::test]
async fn credit_exceeded_accepts_matching_password() {
    let sample = purchase(PaymentType::Credit);
    let id = sample.id().value();
    let inventory = RecordingInventoryGateway::default();
    let (use_case, _) = build_use_case(vec![sample], inventory.clone(), false, true);

    let response = use_case
        .execute(id, Some("secret".into()), Some(Uuid::new_v4()))
        .await
        .expect("confirm");
    assert_eq!(response.status, "CONFIRMED");
    assert_eq!(inventory.0.lock().expect("lock").as_slice(), &[2.0]);
}

#[tokio::test]
async fn rejects_missing_or_already_confirmed_purchase() {
    let (use_case, _) = build_use_case(Vec::new(), RecordingInventoryGateway::default(), true, true);
    let error = use_case.execute(Uuid::new_v4(), None, None).await.expect_err("missing");
    assert!(matches!(error, PurchaseError::NotFound(_)));

    let mut paid = purchase(PaymentType::Cash);
    paid.confirm().expect("paid");
    let id = paid.id().value();
    let (use_case, _) = build_use_case(vec![paid], RecordingInventoryGateway::default(), true, true);
    let error = use_case.execute(id, None, None).await.expect_err("confirmed");
    assert!(matches!(error, PurchaseError::InvalidState(_)));
}
