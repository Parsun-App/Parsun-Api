use app::features::inventory::warehouses::reporting::application::dto::query::model::catalog_pdf_query::CatalogPdfQuery;
use app::features::inventory::warehouses::reporting::application::dto::query::model::catalog_report_query::CatalogReportQuery;
use app::features::inventory::warehouses::reporting::application::ports::out::catalog_report_repository_port::CatalogReportRepositoryPort;
use app::features::inventory::warehouses::reporting::infrastructure::persistence::adapters::catalog_report_repository_adapter::CatalogReportRepositoryAdapter;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_token;
use crate::support::fixtures::{create_category, unique_name};
use crate::warehouses::{create_product_fixture, create_warehouse_fixture};

#[laravel::test]
async fn finds_catalog_and_excel_rows_with_filters(app: Application) {
    let adapter = CatalogReportRepositoryAdapter::new();
    let category_name = unique_name("RepCat");
    let category_id = create_category(&app, &category_name).await;
    let warehouse_name = unique_name("Report Warehouse");
    let warehouse_id = create_warehouse_fixture(&app, &unique_name("RepWH").replace(' ', "-"), &warehouse_name).await;
    let stocked_code = unique_name("REPSTK").replace(' ', "-").to_uppercase();
    let stocked_name = unique_name("Report Stocked");
    let stocked_id = create_product_fixture(&app, category_id, &stocked_code, &stocked_name).await;
    let empty_code = unique_name("REPEMP").replace(' ', "-").to_uppercase();
    let empty_name = unique_name("Report Empty");
    let empty_id = create_product_fixture(&app, category_id, &empty_code, &empty_name).await;
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": stocked_id.to_string(), "quantity": 5 }] }))
        .await
        .assert_created();
    app.put(&format!("/api/products/{empty_id}/stock/minimums"))
        .token(admin_token())
        .json(json!({ "items": [{ "warehouseId": warehouse_id.to_string(), "minimumStock": 1 }] }))
        .await
        .assert_no_content();

    let page = adapter
        .find_catalog(&CatalogReportQuery {
            search: None,
            category_id: Some(category_id),
            warehouse_id: Some(warehouse_id),
            composite: Some(false),
            with_stock: Some(true),
            low_stock: None,
            page: 0,
            size: 10,
        })
        .await
        .expect("catalog");
    assert_eq!(page.total_elements, 1);
    assert_eq!(page.content[0].product_id, stocked_id);
    assert_eq!(page.content[0].sku, stocked_code);
    assert_eq!(page.content[0].product_name, stocked_name);
    assert_eq!(page.content[0].warehouse_name, warehouse_name);
    assert_eq!(page.content[0].category_name, category_name);
    assert_eq!(page.content[0].quantity, 5.0);
    assert_eq!(page.content[0].base_unit, "UNIT");

    let page = adapter
        .find_catalog(&CatalogReportQuery {
            search: Some(empty_name.clone()),
            category_id: Some(category_id),
            warehouse_id: Some(warehouse_id),
            composite: None,
            with_stock: Some(false),
            low_stock: None,
            page: 0,
            size: 10,
        })
        .await
        .expect("catalog search");
    assert_eq!(page.total_elements, 1);
    assert_eq!(page.content[0].product_id, empty_id);
    assert_eq!(page.content[0].quantity, 0.0);

    let excel_rows = adapter
        .find_all_for_excel(&CatalogPdfQuery {
            search: None,
            category_id: Some(category_id),
            warehouse_id: Some(warehouse_id),
            composite: None,
            with_stock: Some(true),
            low_stock: None,
        })
        .await
        .expect("excel rows");
    assert_eq!(excel_rows.len(), 1);
    assert_eq!(excel_rows[0].product_id, stocked_id);

    let zero_rows = adapter
        .find_all_for_excel(&CatalogPdfQuery {
            search: None,
            category_id: Some(category_id),
            warehouse_id: Some(warehouse_id),
            composite: None,
            with_stock: Some(false),
            low_stock: None,
        })
        .await
        .expect("zero rows");
    assert_eq!(zero_rows.len(), 1);
    assert_eq!(zero_rows[0].product_id, empty_id);

    let none = adapter
        .find_catalog(&CatalogReportQuery {
            search: Some(unique_name("NoReportMatch")),
            category_id: None,
            warehouse_id: None,
            composite: None,
            with_stock: None,
            low_stock: None,
            page: 0,
            size: 10,
        })
        .await
        .expect("empty");
    assert_eq!(none.total_elements, 0);
    let _ = Uuid::new_v4();
}
