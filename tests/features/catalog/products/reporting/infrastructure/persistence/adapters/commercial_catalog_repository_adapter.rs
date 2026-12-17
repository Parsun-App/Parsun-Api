use app::features::catalog::products::reporting::application::dto::query::model::CommercialCatalogQuery;
use app::features::catalog::products::reporting::application::ports::r#out::commercial_catalog_repository_port::CommercialCatalogRepositoryPort;
use app::features::catalog::products::reporting::infrastructure::persistence::adapters::CommercialCatalogRepositoryAdapter;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_token;
use crate::support::fixtures::{create_category, create_price_type, unique_name};

async fn create_product(
    app: &Application,
    category_id: Uuid,
    code: &str,
    name: &str,
    price_type_id: Uuid,
    active: bool,
) -> Uuid {
    let response = app
        .post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": code,
            "name": name,
            "description": "Catalog description",
            "categoryId": category_id.to_string(),
            "active": active,
            "productPrices": [{
                "priceTypeId": price_type_id.to_string(),
                "price": 12.5
            }]
        }))
        .await;
    response.assert_created();
    if !active {
        let id = response.json()["id"].as_str().expect("id").to_owned();
        app.put(&format!("/api/products/{id}"))
            .token(admin_token())
            .json(json!({
                "name": name,
                "categoryId": category_id.to_string(),
                "active": false
            }))
            .await
            .assert_ok();
    }
    response.json()["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("product id")
}

#[laravel::test]
async fn finds_catalog_with_filters_and_price_type(app: Application) {
    let adapter = CommercialCatalogRepositoryAdapter::new();
    let category_name = unique_name("Catalog Cat");
    let category_id = create_category(&app, &category_name).await;
    let price_type_name = unique_name("Catalog PT");
    let price_type_id = create_price_type(&app, &price_type_name).await;
    let prefix = unique_name("CatalogPrefix");
    let active_code = unique_name("CAT").replace(' ', "-").to_uppercase();
    let active_id = create_product(
        &app,
        category_id,
        &active_code,
        &format!("{prefix} Active"),
        price_type_id,
        true,
    )
    .await;
    create_product(
        &app,
        category_id,
        &unique_name("CATINACTIVE").replace(' ', "-").to_uppercase(),
        &format!("{prefix} Inactive"),
        price_type_id,
        false,
    )
    .await;

    let items = adapter
        .find_catalog(&CommercialCatalogQuery {
            search: Some(prefix.clone()),
            category_id: Some(category_id),
            category_ids: None,
            warehouse_ids: None,
            show_stock: None,
            price_type_id: Some(price_type_id),
            active: Some(true),
        })
        .await
        .expect("catalog");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].product_id, active_id);
    assert_eq!(items[0].sku, active_code);
    assert_eq!(items[0].category_name, category_name);
    assert_eq!(items[0].price_type_name.as_deref(), Some(price_type_name.as_str()));
    assert_eq!(items[0].price, Some("12.5".parse().expect("decimal")));
    assert_eq!(items[0].description.as_deref(), Some("Catalog description"));

    let inactive = adapter
        .find_catalog(&CommercialCatalogQuery {
            search: Some(prefix.clone()),
            category_id: Some(category_id),
            category_ids: None,
            warehouse_ids: None,
            show_stock: None,
            price_type_id: Some(price_type_id),
            active: Some(false),
        })
        .await
        .expect("inactive catalog");
    assert_eq!(inactive.len(), 1);
    assert!(inactive[0].product_name.ends_with("Inactive"));

    let none = adapter
        .find_catalog(&CommercialCatalogQuery {
            search: Some(unique_name("NoMatch")),
            category_id: None,
            category_ids: None,
            warehouse_ids: None,
            show_stock: None,
            price_type_id: None,
            active: None,
        })
        .await
        .expect("empty catalog");
    assert!(none.is_empty());
}

async fn create_warehouse_http(app: &Application) -> Uuid {
    let response = app
        .post("/api/warehouses")
        .token(admin_token())
        .json(json!({
            "code": unique_name("CatWH").replace(' ', "-"),
            "name": unique_name("Catalog Warehouse"),
            "address": "Calle Principal",
            "state": "Distrito Capital",
            "municipality": "Caracas",
            "postalCode": "1010"
        }))
        .await;
    response.assert_created();
    response.json()["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("warehouse id")
}

#[laravel::test]
async fn filters_categories_and_computes_stock_only_when_requested(app: Application) {
    let adapter = CommercialCatalogRepositoryAdapter::new();
    let category_name = unique_name("Stock Catalog Cat");
    let category_id = create_category(&app, &category_name).await;
    let other_category_id = create_category(&app, &unique_name("Other Stock Cat")).await;
    let price_type_id = create_price_type(&app, &unique_name("Stock Catalog PT")).await;
    let warehouse_id = create_warehouse_http(&app).await;
    let other_warehouse_id = create_warehouse_http(&app).await;
    let prefix = unique_name("StockCatalog");
    let product_id = create_product(
        &app,
        category_id,
        &unique_name("STOCKP").replace(' ', "-").to_uppercase(),
        &format!("{prefix} Product"),
        price_type_id,
        true,
    )
    .await;
    create_product(
        &app,
        other_category_id,
        &unique_name("OTHERP").replace(' ', "-").to_uppercase(),
        &format!("{prefix} Other"),
        price_type_id,
        true,
    )
    .await;
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "quantity": 5 }] }))
        .await
        .assert_created();
    app.post(&format!("/api/warehouses/{other_warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({ "items": [{ "productId": product_id.to_string(), "quantity": 3 }] }))
        .await
        .assert_created();

    let with_stock = adapter
        .find_catalog(&CommercialCatalogQuery {
            search: Some(prefix.clone()),
            category_id: None,
            category_ids: Some(vec![category_id]),
            warehouse_ids: Some(vec![warehouse_id]),
            show_stock: Some(true),
            price_type_id: Some(price_type_id),
            active: Some(true),
        })
        .await
        .expect("with stock");
    assert_eq!(with_stock.len(), 1);
    assert_eq!(with_stock[0].product_id, product_id);
    assert_eq!(with_stock[0].base_unit, "UNIT");
    assert_eq!(with_stock[0].stock, Some(5.0));

    let only_stock = adapter
        .find_catalog(&CommercialCatalogQuery {
            search: Some(prefix.clone()),
            category_id: None,
            category_ids: None,
            warehouse_ids: Some(vec![warehouse_id, other_warehouse_id]),
            show_stock: Some(true),
            price_type_id: Some(price_type_id),
            active: Some(true),
        })
        .await
        .expect("only stock");
    assert_eq!(only_stock.len(), 1);
    assert_eq!(only_stock[0].product_id, product_id);
    assert_eq!(only_stock[0].stock, Some(8.0));

    let all_products = adapter
        .find_catalog(&CommercialCatalogQuery {
            search: Some(prefix.clone()),
            category_id: None,
            category_ids: None,
            warehouse_ids: Some(vec![warehouse_id, other_warehouse_id]),
            show_stock: Some(false),
            price_type_id: Some(price_type_id),
            active: Some(true),
        })
        .await
        .expect("all products");
    assert_eq!(all_products.len(), 2);
    let found = all_products
        .iter()
        .find(|row| row.product_id == product_id)
        .expect("product");
    assert_eq!(found.stock, Some(8.0));
    let zero = all_products
        .iter()
        .find(|row| row.product_id != product_id)
        .expect("zero stock product");
    assert_eq!(zero.stock, Some(0.0));
}
