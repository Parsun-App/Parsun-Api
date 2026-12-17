use std::collections::HashMap;

use app::features::procurement::purchases::{
    application::{
        ports::out::{
            purchase_payment_query::PurchasePaymentQuery,
            purchase_warehouse_gateway::{PurchaseWarehouseGateway, Stock, Warehouse},
        },
        services::purchase_detail_response_assembler::PurchaseDetailResponseAssembler,
    },
    domain::{
        entity::{purchase::Purchase, purchase_line::PurchaseLine, purchase_line_allocation::PurchaseLineAllocation},
        exceptions::PurchaseError,
        valueobjects::{payment_type::PaymentType, purchase_number::PurchaseNumber},
    },
};
use uuid::Uuid;

#[derive(Clone)]
struct FakeWarehouseGateway {
    warehouses: HashMap<Uuid, Warehouse>,
}

impl PurchaseWarehouseGateway for FakeWarehouseGateway {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Warehouse>, PurchaseError> {
        Ok(self.warehouses.get(&id).cloned())
    }

    async fn active_warehouses(&self) -> Result<Vec<Warehouse>, PurchaseError> {
        Ok(self.warehouses.values().cloned().collect())
    }

    async fn find_by_product_id(&self, _product_id: Uuid) -> Result<Vec<Stock>, PurchaseError> {
        Ok(Vec::new())
    }
}

#[derive(Clone)]
struct FakePaymentQuery(f64);

impl PurchasePaymentQuery for FakePaymentQuery {
    async fn find_paid_amount(&self, _purchase_id: Uuid) -> Result<f64, PurchaseError> {
        Ok(self.0)
    }
}

fn purchase(warehouse_id: Uuid) -> Purchase {
    let allocation = PurchaseLineAllocation::create(warehouse_id, 2.0).expect("allocation");
    let line = PurchaseLine::create(Uuid::new_v4(), "Harina", "P-001", 2.0, 10.0, vec![allocation]).expect("line");
    Purchase::create(
        PurchaseNumber::reconstitute("PUR-2026-00001".into()),
        Uuid::new_v4(),
        "Proveedor",
        "J-12345678-9",
        Uuid::new_v4(),
        "Gabriel",
        PaymentType::Credit,
        None,
        vec![line],
        Some("2026-12-01".into()),
        Some("2026-12-31".into()),
    )
    .expect("purchase")
}

#[tokio::test]
async fn assembles_detail_with_warehouse_names_and_paid_amount() {
    let warehouse_id = Uuid::new_v4();
    let warehouses = HashMap::from([(
        warehouse_id,
        Warehouse {
            id: warehouse_id,
            code: "W-01".into(),
            name: "Principal".into(),
        },
    )]);
    let assembler = PurchaseDetailResponseAssembler::new(FakeWarehouseGateway { warehouses }, FakePaymentQuery(5.0));

    let sample = purchase(warehouse_id);
    let detail = assembler.to_detail_response(&sample).await.expect("detail");
    assert_eq!(detail.total_paid, 5.0);
    assert_eq!(detail.balance, 15.0);
    assert_eq!(detail.lines[0].allocations[0].warehouse_name, "Principal");

    let mut returned = HashMap::new();
    returned.insert(detail.lines[0].id, 1.0);
    let detail = assembler
        .to_detail_response_with_returns(&sample, returned)
        .await
        .expect("detail");
    assert_eq!(detail.lines[0].returned_quantity, 1.0);
}
