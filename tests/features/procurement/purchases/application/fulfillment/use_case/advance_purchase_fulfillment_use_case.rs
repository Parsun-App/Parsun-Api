use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use app::features::procurement::purchases::{
    application::{
        fulfillment::{
            model::purchase_fulfillment_stage::PurchaseFulfillmentStage,
            use_case::advance_purchase_fulfillment_use_case::AdvancePurchaseFulfillmentUseCase,
        },
        ports::out::{
            purchase_payment_query::PurchasePaymentQuery,
            purchase_warehouse_gateway::{PurchaseWarehouseGateway, Stock, Warehouse},
        },
        services::purchase_detail_response_assembler::PurchaseDetailResponseAssembler,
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
async fn advances_through_all_fulfillment_stages_and_rejects_invalid_ones() {
    let sample = purchase();
    let id = sample.id().value();
    let repository = FakePurchaseRepository(Arc::new(Mutex::new(vec![sample])));
    let assembler = PurchaseDetailResponseAssembler::new(FakeWarehouseGateway::default(), FakePaymentQuery);
    let use_case = AdvancePurchaseFulfillmentUseCase::new(repository.clone(), assembler);

    let response = use_case
        .execute(id, PurchaseFulfillmentStage::Manufacturing, None)
        .await
        .expect("manufacturing");
    assert_eq!(response.status, "MANUFACTURING");
    assert_eq!(PurchaseFulfillmentStage::Manufacturing.name(), "MANUFACTURING");

    let error = use_case
        .execute(id, PurchaseFulfillmentStage::Manufacturing, None)
        .await
        .expect_err("already manufacturing");
    assert!(matches!(error, PurchaseError::InvalidState(_)));

    let response = use_case
        .execute(id, PurchaseFulfillmentStage::Sent, None)
        .await
        .expect("sent");
    assert_eq!(response.status, "SENT");
    let response = use_case
        .execute(id, PurchaseFulfillmentStage::Receiving, None)
        .await
        .expect("receiving");
    assert_eq!(response.status, "RECEIVING");
    let error = use_case
        .execute(id, PurchaseFulfillmentStage::Sent, None)
        .await
        .expect_err("invalid");
    assert!(matches!(error, PurchaseError::InvalidState(_)));

    let error = use_case
        .execute(Uuid::new_v4(), PurchaseFulfillmentStage::Sent, None)
        .await
        .expect_err("missing");
    assert!(matches!(error, PurchaseError::NotFound(_)));
}
