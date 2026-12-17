use app::features::inventory::warehouses::reporting::application::dto::query::model::stock_pdf_query::{StockGroupBy, StockPdfQuery};
use app::features::inventory::warehouses::reporting::application::ports::out::stock_report_repository_port::StockReportRepositoryPort;
use app::features::inventory::warehouses::reporting::infrastructure::persistence::adapters::stock_report_repository_adapter::StockReportRepositoryAdapter;
use laravel::testing::prelude::*;

use crate::support::auth::admin_token;
use crate::support::fixtures::{create_category, unique_name};
use crate::warehouses::{create_product_fixture, create_warehouse_fixture};

#[laravel::test]
async fn returns_stock_rows_with_status_and_filters(app: Application) {
    let adapter = StockReportRepositoryAdapter::new();
    let category_name = unique_name("StockRepCat");
    let category_id = create_category(&app, &category_name).await;
    let warehouse_name = unique_name("Stock Report Warehouse");
    let warehouse_id =
        create_warehouse_fixture(&app, &unique_name("StockRepWH").replace(' ', "-"), &warehouse_name).await;
    let stocked_id = create_product_fixture(
        &app,
        category_id,
        &unique_name("SREPSTK").replace(' ', "-"),
        &unique_name("Stock Report Stocked"),
    )
    .await;
    let empty_id = create_product_fixture(
        &app,
        category_id,
        &unique_name("SREPEMP").replace(' ', "-"),
        &unique_name("Stock Report Empty"),
    )
    .await;
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": stocked_id.to_string(), "quantity": 3 }] }))
        .await
        .assert_created();
    app.put(&format!("/api/products/{empty_id}/stock/minimums"))
        .token(admin_token())
        .json(json!({ "items": [{ "warehouseId": warehouse_id.to_string(), "minimumStock": 1 }] }))
        .await
        .assert_no_content();

    let all = adapter
        .find_all_for_pdf(&StockPdfQuery {
            warehouse_ids: vec![warehouse_id],
            category_ids: vec![category_id],
            with_stock: None,
            low_stock: None,
            group_by: StockGroupBy::Warehouse,
        })
        .await
        .expect("all");
    assert_eq!(all.len(), 2);
    let in_stock = all.iter().find(|row| row.status == "IN_STOCK").expect("in stock");
    assert_eq!(in_stock.quantity, 3.0);
    let out_stock = all
        .iter()
        .find(|row| row.status == "OUT_OF_STOCK")
        .expect("out of stock");
    assert_eq!(out_stock.quantity, 0.0);
    assert_eq!(out_stock.warehouse_name, warehouse_name);
    assert_eq!(out_stock.category_name, category_name);
    assert_eq!(out_stock.base_unit, "UNIT");

    let only_in = adapter
        .find_all_for_pdf(&StockPdfQuery {
            warehouse_ids: vec![warehouse_id],
            category_ids: vec![category_id],
            with_stock: Some(true),
            low_stock: None,
            group_by: StockGroupBy::Warehouse,
        })
        .await
        .expect("with stock");
    assert_eq!(only_in.len(), 1);
    assert_eq!(only_in[0].status, "IN_STOCK");

    let only_out = adapter
        .find_all_for_pdf(&StockPdfQuery {
            warehouse_ids: vec![warehouse_id],
            category_ids: vec![category_id],
            with_stock: Some(false),
            low_stock: None,
            group_by: StockGroupBy::Warehouse,
        })
        .await
        .expect("without stock");
    assert_eq!(only_out.len(), 1);
    assert_eq!(only_out[0].status, "OUT_OF_STOCK");
}
