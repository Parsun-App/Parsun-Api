use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use app::features::procurement::purchases::{
    application::{
        create::{
            request::create_purchase_request::{AllocationRequest, CreatePurchaseRequest, LineRequest},
            use_case::create_purchase_use_case::CreatePurchaseUseCase,
        },
        ports::out::{
            purchase_actor_gateway::{ActorEntry, PurchaseActorGateway},
            purchase_payment_query::PurchasePaymentQuery,
            purchase_product_gateway::{ProductEntry, PurchaseProductGateway},
            purchase_supplier_gateway::{PurchaseSupplierGateway, SupplierEntry},
            purchase_warehouse_gateway::{PurchaseWarehouseGateway, Stock, Warehouse},
        },
        services::purchase_detail_response_assembler::PurchaseDetailResponseAssembler,
    },
    domain::{
        entity::purchase::Purchase, exceptions::PurchaseError, repository::purchase_repository::PurchaseRepository,
        valueobjects::purchase_id::PurchaseId,
    },
};
use uuid::Uuid;

#[derive(Clone)]
struct FakePurchaseRepository(Arc<Mutex<Vec<Purchase>>>);

impl PurchaseRepository for FakePurchaseRepository {
    async fn save(&self, purchase: &Purchase) -> Result<Purchase, PurchaseError> {
        self.0.lock().expect("lock").push(purchase.clone());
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
        Ok(7)
    }

    async fn exists_by_supplier_id(&self, _supplier_id: Uuid) -> Result<bool, PurchaseError> {
        Ok(false)
    }

    async fn find_supplier_ids_with_purchases(&self, _supplier_ids: &[Uuid]) -> Result<Vec<Uuid>, PurchaseError> {
        Ok(Vec::new())
    }
}

#[derive(Clone)]
struct FakeSupplierGateway {
    supplier: SupplierEntry,
    credit_days: i32,
}

impl PurchaseSupplierGateway for FakeSupplierGateway {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<SupplierEntry>, PurchaseError> {
        Ok((self.supplier.id == id).then(|| self.supplier.clone()))
    }

    async fn credit_days(&self, id: Uuid) -> Result<i32, PurchaseError> {
        Ok(if self.supplier.id == id { self.credit_days } else { 0 })
    }

    async fn find_by_ids(&self, ids: &[Uuid]) -> Result<Vec<SupplierEntry>, PurchaseError> {
        Ok(ids
            .iter()
            .filter(|id| **id == self.supplier.id)
            .map(|_| self.supplier.clone())
            .collect())
    }
}

#[derive(Clone)]
struct FakeProductGateway(Option<ProductEntry>);

impl PurchaseProductGateway for FakeProductGateway {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductEntry>, PurchaseError> {
        Ok(self.0.as_ref().filter(|product| product.id == id).cloned())
    }
}

#[derive(Clone)]
struct FakeActorGateway(ActorEntry);

impl PurchaseActorGateway for FakeActorGateway {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ActorEntry>, PurchaseError> {
        Ok((self.0.id == id).then(|| self.0.clone()))
    }

    async fn matches_password(&self, _id: Uuid, _password: &str) -> Result<bool, PurchaseError> {
        Ok(false)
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

type TestUseCase = CreatePurchaseUseCase<
    FakePurchaseRepository,
    FakeSupplierGateway,
    FakeProductGateway,
    FakeActorGateway,
    FakeWarehouseGateway,
    FakePaymentQuery,
>;

struct Fixture {
    use_case: TestUseCase,
    repository: FakePurchaseRepository,
    supplier_id: Uuid,
    product_id: Uuid,
    warehouse_id: Uuid,
    actor_id: Uuid,
}

fn make_fixture(product: Option<ProductEntry>) -> Fixture {
    let supplier_id = Uuid::new_v4();
    let actor_id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let product_id = product.as_ref().map(|p| p.id).unwrap_or_else(Uuid::new_v4);
    let repository = FakePurchaseRepository(Arc::new(Mutex::new(Vec::new())));
    let warehouse = Warehouse {
        id: warehouse_id,
        code: "W-01".into(),
        name: "Principal".into(),
    };
    let assembler = PurchaseDetailResponseAssembler::new(
        FakeWarehouseGateway(HashMap::from([(warehouse_id, warehouse)])),
        FakePaymentQuery,
    );
    let use_case = CreatePurchaseUseCase::new(
        repository.clone(),
        FakeSupplierGateway {
            supplier: SupplierEntry {
                id: supplier_id,
                name: "Proveedor".into(),
                rif: "J-12345678-9".into(),
            },
            credit_days: 30,
        },
        FakeProductGateway(product),
        FakeActorGateway(ActorEntry {
            id: actor_id,
            name: "Gabriel".into(),
        }),
        assembler,
    );
    Fixture {
        use_case,
        repository,
        supplier_id,
        product_id,
        warehouse_id,
        actor_id,
    }
}

fn product_entry(id: Uuid, sell_by_lot: bool) -> ProductEntry {
    ProductEntry {
        id,
        code: "P-001".into(),
        name: "Harina".into(),
        base_unit: "UNIT".into(),
        sell_by_lot,
        lot_type: sell_by_lot.then(|| "CAJA".into()),
        units_per_lot: sell_by_lot.then_some(6),
    }
}

fn request(fixture: &Fixture, quantity: f64) -> CreatePurchaseRequest {
    CreatePurchaseRequest {
        supplier_id: Some(fixture.supplier_id),
        warehouse_id: None,
        payment_type: None,
        issue_date: Some("2026-12-01".into()),
        due_date: None,
        notes: Some("Notas".into()),
        lines: Some(vec![LineRequest {
            product_id: Some(fixture.product_id),
            quantity: Some(quantity),
            unit_cost: Some(10.0),
            warehouse_allocations: Some(vec![AllocationRequest {
                warehouse_id: Some(fixture.warehouse_id),
                quantity: Some(quantity),
            }]),
        }]),
    }
}

#[tokio::test]
async fn creates_purchase_with_defaults_credit_days_and_sequence() {
    let product_id = Uuid::new_v4();
    let fixture = make_fixture(Some(product_entry(product_id, true)));
    let response = fixture
        .use_case
        .execute(request(&fixture, 2.0), fixture.actor_id)
        .await
        .expect("created");

    assert_eq!(response.purchase_number, "PUR-2026-00007");
    assert_eq!(response.status, "DRAFT");
    assert_eq!(response.payment_type, "CREDIT");
    assert_eq!(response.issue_date, "2026-12-01");
    assert_eq!(response.due_date, "2026-12-31");
    assert_eq!(response.subtotal, 20.0);
    assert_eq!(response.supplier_name, "Proveedor");
    assert_eq!(response.created_by_name, "Gabriel");
    assert_eq!(response.lines[0].base_quantity, 12.0);
    assert!(response.lines[0].sell_by_lot);
    assert_eq!(fixture.repository.0.lock().expect("lock").len(), 1);
}

#[tokio::test]
async fn validates_supplier_lines_product_and_allocations() {
    let product_id = Uuid::new_v4();
    let fixture = make_fixture(Some(product_entry(product_id, false)));

    let mut invalid = request(&fixture, 1.0);
    invalid.supplier_id = None;
    let error = fixture
        .use_case
        .execute(invalid, fixture.actor_id)
        .await
        .expect_err("missing supplier");
    assert!(matches!(error, PurchaseError::Validation(_)));

    let mut invalid = request(&fixture, 1.0);
    invalid.supplier_id = Some(Uuid::new_v4());
    let error = fixture
        .use_case
        .execute(invalid, fixture.actor_id)
        .await
        .expect_err("unknown supplier");
    assert!(matches!(error, PurchaseError::Validation(_)));

    let mut invalid = request(&fixture, 1.0);
    invalid.lines = Some(Vec::new());
    let error = fixture
        .use_case
        .execute(invalid, fixture.actor_id)
        .await
        .expect_err("no lines");
    assert!(matches!(error, PurchaseError::Validation(_)));

    let mut invalid = request(&fixture, 1.0);
    invalid.lines.as_mut().unwrap()[0].warehouse_allocations = Some(Vec::new());
    let error = fixture
        .use_case
        .execute(invalid, fixture.actor_id)
        .await
        .expect_err("no allocations");
    assert!(matches!(error, PurchaseError::Validation(_)));

    let mut invalid = request(&fixture, 1.0);
    invalid.lines.as_mut().unwrap()[0]
        .warehouse_allocations
        .as_mut()
        .unwrap()[0]
        .quantity = Some(0.0);
    let error = fixture
        .use_case
        .execute(invalid, fixture.actor_id)
        .await
        .expect_err("invalid allocation");
    assert!(matches!(error, PurchaseError::Validation(_)));

    let missing_product = make_fixture(None);
    let error = missing_product
        .use_case
        .execute(request(&missing_product, 1.0), missing_product.actor_id)
        .await
        .expect_err("missing product");
    assert!(matches!(error, PurchaseError::Validation(_)));
}
