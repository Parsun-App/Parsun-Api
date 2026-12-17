use app::features::inventory::warehouses::stock::application::exceptions::StockError;
use app::features::inventory::warehouses::stock::application::minimum::request::update_product_minimum_stock_request::UpdateProductMinimumStockRequest;
use app::features::inventory::warehouses::stock::application::minimum::request::warehouse_minimum_stock_item::WarehouseMinimumStockItem;
use app::features::inventory::warehouses::stock::application::minimum::use_case::update_product_minimum_stock_use_case::UpdateProductMinimumStockUseCase;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::warehouses::stock::domain::repository::warehouse_stock_repository::FakeWarehouseStockRepository;

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

fn item(warehouse_id: Option<&str>, minimum: Option<&str>) -> WarehouseMinimumStockItem {
    WarehouseMinimumStockItem {
        warehouse_id: warehouse_id.map(str::to_owned),
        minimum_stock: minimum.map(dec),
    }
}

#[tokio::test]
async fn updates_minimums_creating_missing_stock_rows() {
    let warehouse_a = Uuid::new_v4();
    let warehouse_b = Uuid::new_v4();
    let product_id = Uuid::new_v4();
    let stocks = FakeWarehouseStockRepository::new();
    let use_case = UpdateProductMinimumStockUseCase::new(stocks.clone());

    use_case
        .execute(
            product_id,
            UpdateProductMinimumStockRequest {
                items: Some(vec![
                    item(Some(&warehouse_a.to_string()), Some("5")),
                    item(Some(&warehouse_b.to_string()), Some("2.5")),
                ]),
            },
        )
        .await
        .expect("updated");

    let stored = stocks.stored();
    assert_eq!(stored.len(), 2);
    assert_eq!(stored[0].minimum_stock(), dec("5"));
    assert_eq!(stored[1].minimum_stock(), dec("2.5"));
    assert_eq!(stored[0].quantity(), dec("0"));
}

#[tokio::test]
async fn validates_request_items() {
    let stocks = FakeWarehouseStockRepository::new();
    let use_case = UpdateProductMinimumStockUseCase::new(stocks);
    let product_id = Uuid::new_v4();

    let error = use_case
        .execute(product_id, UpdateProductMinimumStockRequest { items: None })
        .await
        .expect_err("no items");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(
            product_id,
            UpdateProductMinimumStockRequest {
                items: Some(Vec::new()),
            },
        )
        .await
        .expect_err("empty items");
    assert!(matches!(error, StockError::Validation(_)));

    let warehouse_id = Uuid::new_v4().to_string();
    let error = use_case
        .execute(
            product_id,
            UpdateProductMinimumStockRequest {
                items: Some(vec![item(None, Some("1"))]),
            },
        )
        .await
        .expect_err("missing warehouse");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(
            product_id,
            UpdateProductMinimumStockRequest {
                items: Some(vec![item(Some("not-a-uuid"), Some("1"))]),
            },
        )
        .await
        .expect_err("bad warehouse");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(
            product_id,
            UpdateProductMinimumStockRequest {
                items: Some(vec![item(Some(&warehouse_id), None)]),
            },
        )
        .await
        .expect_err("missing minimum");
    assert!(matches!(error, StockError::Validation(_)));
    let error = use_case
        .execute(
            product_id,
            UpdateProductMinimumStockRequest {
                items: Some(vec![item(Some(&warehouse_id), Some("-1"))]),
            },
        )
        .await
        .expect_err("negative minimum");
    assert!(matches!(error, StockError::Validation(_)));
}
