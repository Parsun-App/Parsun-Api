use std::collections::HashMap;

use app::features::procurement::purchases::{
    application::{
        ports::out::{
            purchase_product_catalog_gateway::{ProductCatalogEntry, PurchaseProductCatalogGateway},
            purchase_warehouse_gateway::{PurchaseWarehouseGateway, Stock, Warehouse},
        },
        products::use_case::get_products_for_purchase_use_case::GetProductsForPurchaseUseCase,
    },
    domain::exceptions::PurchaseError,
};
use app::shared::dto::PageResponse;
use uuid::Uuid;

#[derive(Clone)]
struct FakeCatalogGateway {
    entries: Vec<ProductCatalogEntry>,
}

impl PurchaseProductCatalogGateway for FakeCatalogGateway {
    async fn find(
        &self,
        search: Option<&str>,
        category_id: Option<Uuid>,
        page: i64,
        size: i64,
    ) -> Result<PageResponse<ProductCatalogEntry>, PurchaseError> {
        let filtered: Vec<ProductCatalogEntry> = self
            .entries
            .iter()
            .filter(|entry| search.is_none_or(|term| entry.name.to_lowercase().contains(&term.to_lowercase())))
            .filter(|entry| category_id.is_none_or(|id| entry.category_id == id))
            .cloned()
            .collect();
        let total = filtered.len() as i64;
        let start = (page * size) as usize;
        let content = filtered.into_iter().skip(start).take(size as usize).collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}

#[derive(Clone)]
struct FakeWarehouseGateway {
    warehouses: HashMap<Uuid, Warehouse>,
    stocks: HashMap<Uuid, Vec<Stock>>,
}

impl PurchaseWarehouseGateway for FakeWarehouseGateway {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Warehouse>, PurchaseError> {
        Ok(self.warehouses.get(&id).cloned())
    }

    async fn active_warehouses(&self) -> Result<Vec<Warehouse>, PurchaseError> {
        Ok(self.warehouses.values().cloned().collect())
    }

    async fn find_by_product_id(&self, product_id: Uuid) -> Result<Vec<Stock>, PurchaseError> {
        Ok(self.stocks.get(&product_id).cloned().unwrap_or_default())
    }
}

#[tokio::test]
async fn builds_purchase_products_with_warehouse_stock_aggregation() {
    let product_id = Uuid::new_v4();
    let category_id = Uuid::new_v4();
    let warehouse_a = Uuid::new_v4();
    let warehouse_b = Uuid::new_v4();
    let warehouses = HashMap::from([
        (
            warehouse_a,
            Warehouse {
                id: warehouse_a,
                code: "W-01".into(),
                name: "Principal".into(),
            },
        ),
        (
            warehouse_b,
            Warehouse {
                id: warehouse_b,
                code: "W-02".into(),
                name: "Secundario".into(),
            },
        ),
    ]);
    let stocks = HashMap::from([(
        product_id,
        vec![Stock {
            warehouse_id: warehouse_a,
            quantity: 10.0,
            reserved: 2.0,
            available: 8.0,
            minimum_stock: 4.0,
        }],
    )]);
    let use_case = GetProductsForPurchaseUseCase::new(
        FakeCatalogGateway {
            entries: vec![ProductCatalogEntry {
                id: product_id,
                code: "P-001".into(),
                name: "Harina".into(),
                category_id,
                category_name: "Alimentos".into(),
                active: true,
                purchase_price: Some(9.5),
                base_unit: "UNIT".into(),
                sell_by_lot: false,
                lot_type: None,
                units_per_lot: None,
            }],
        },
        FakeWarehouseGateway { warehouses, stocks },
    );

    let page = use_case
        .execute(Some("har".into()), Some(category_id), -1, 0)
        .await
        .expect("page");
    assert_eq!(page.total_elements, 1);
    assert_eq!(page.size, 10);
    assert_eq!(page.number, 0);
    let product = &page.content[0];
    assert_eq!(product.id, product_id.to_string());
    assert_eq!(product.stock, 10.0);
    assert_eq!(product.purchase_price, Some(9.5));
    assert_eq!(product.stock_items.len(), 2);
    let principal = product
        .stock_items
        .iter()
        .find(|item| item.warehouse_code == "W-01")
        .expect("principal");
    assert_eq!(principal.available, 8.0);
    let secondary = product
        .stock_items
        .iter()
        .find(|item| item.warehouse_code == "W-02")
        .expect("secondary");
    assert_eq!(secondary.quantity, 0.0);
}
