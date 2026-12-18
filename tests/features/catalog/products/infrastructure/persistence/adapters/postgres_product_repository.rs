use app::features::catalog::products::domain::entity::product::Product;
use app::features::catalog::products::domain::entity::product_component::ProductComponent;
use app::features::catalog::products::domain::exceptions::ProductError;
use app::features::catalog::products::domain::repository::{
    ProductListFilters, ProductOrderFilters, ProductRepository,
};
use app::features::catalog::products::domain::valueobjects::product_price::ProductPrice;
use app::features::catalog::products::infrastructure::persistence::adapters::PostgresProductRepository;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_token;
use crate::support::fixtures::{create_category, create_price_type, unique_name};

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

fn product(code: &str, name: &str, category_id: Uuid) -> Product {
    Product::create(
        Some(code),
        Some(name),
        Some("Description"),
        Some(category_id),
        false,
        None,
        false,
        None,
        None,
        Some(dec("10.50")),
    )
    .expect("product")
}

async fn create_warehouse(app: &Application) -> Uuid {
    let response = app
        .post("/api/warehouses")
        .token(admin_token())
        .json(json!({
            "code": unique_name("ADWH").replace(' ', "-"),
            "name": unique_name("Adapter Warehouse"),
            "address": "Calle 2"
        }))
        .await;
    response.assert_created();
    response.json()["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("warehouse id")
}

#[laravel::test]
async fn saves_finds_updates_and_deletes_product(app: Application) {
    let repository = PostgresProductRepository::new();
    let category_id = create_category(&app, &unique_name("Repo Cat")).await;
    let price_type_id = create_price_type(&app, &unique_name("Repo PT")).await;
    let code = unique_name("REPO").replace(' ', "-").to_uppercase();
    let mut product = product(&code, &unique_name("Repo Product"), category_id);
    product.set_product_prices(vec![
        ProductPrice::create(Some(price_type_id), Some(dec("18.25")), Some(dec("15"))).expect("price"),
    ]);

    let saved = repository.insert(&product).await.expect("insert");
    assert_eq!(saved.id(), product.id());
    assert_eq!(saved.code(), code);
    assert_eq!(saved.product_prices().len(), 1);
    assert_eq!(saved.product_prices()[0].price(), &dec("18.25"));
    assert!(repository.exists_by_code(&code, None).await.expect("exists"));
    assert!(
        !repository
            .exists_by_code(&code, Some(product.id()))
            .await
            .expect("exists exclude")
    );

    let found = repository
        .find_by_id(product.id())
        .await
        .expect("find")
        .expect("persisted");
    assert_eq!(found.name(), saved.name());
    assert_eq!(found.category_id(), category_id);
    assert_eq!(found.purchase_price(), Some(&dec("10.50")));

    product
        .update(
            Some("Updated Name"),
            Some("Updated description"),
            Some(category_id),
            Some(dec("20")),
            Some(false),
        )
        .expect("domain update");
    product.assign_photo("products/updated.png".into());
    product.set_product_prices(vec![
        ProductPrice::create(Some(price_type_id), Some(dec("21")), None).expect("price"),
    ]);
    let updated = repository.update(&product).await.expect("update");
    assert_eq!(updated.name(), "Updated Name");
    assert!(!updated.active());
    assert_eq!(updated.photo(), Some("products/updated.png"));
    assert_eq!(updated.product_prices()[0].price(), &dec("21"));

    repository.delete(product.id()).await.expect("delete");
    assert!(repository.find_by_id(product.id()).await.expect("find").is_none());
    assert!(!repository.exists_by_code(&code, None).await.expect("exists"));
}

#[laravel::test]
async fn persists_and_replaces_product_components(app: Application) {
    let repository = PostgresProductRepository::new();
    let category_id = create_category(&app, &unique_name("Comp Cat")).await;
    let component = product(
        &unique_name("CMP").replace(' ', "-"),
        &unique_name("Component"),
        category_id,
    );
    let saved_component = repository.insert(&component).await.expect("insert component");

    let mut parent = Product::create(
        Some(&unique_name("KIT").replace(' ', "-")),
        Some(&unique_name("Parent")),
        None,
        Some(category_id),
        true,
        None,
        false,
        None,
        None,
        None,
    )
    .expect("parent");
    parent
        .set_components(vec![
            ProductComponent::new(Uuid::new_v4(), parent.id(), Some(saved_component.id()), Some(dec("2")))
                .expect("component"),
        ])
        .expect("set components");
    let saved_parent = repository.insert(&parent).await.expect("insert parent");
    let found = repository
        .find_by_id(saved_parent.id())
        .await
        .expect("find")
        .expect("parent");
    assert_eq!(found.components().len(), 1);
    assert_eq!(found.components()[0].component_product_id(), saved_component.id());
    assert_eq!(found.components()[0].quantity(), &dec("2"));

    parent
        .set_components(vec![
            ProductComponent::new(Uuid::new_v4(), parent.id(), Some(saved_component.id()), Some(dec("4")))
                .expect("component"),
        ])
        .expect("set components");
    repository.update(&parent).await.expect("update parent");
    let found = repository.find_by_id(parent.id()).await.expect("find").expect("parent");
    assert_eq!(found.components().len(), 1);
    assert_eq!(found.components()[0].quantity(), &dec("4"));

    repository
        .delete_component_references_by_product_id(saved_component.id())
        .await
        .expect("delete references");
    let found = repository.find_by_id(parent.id()).await.expect("find").expect("parent");
    assert!(found.components().is_empty());
}

#[laravel::test]
async fn filters_lists_and_reports_stock_relationships(app: Application) {
    let repository = PostgresProductRepository::new();
    let category_name = unique_name("Filter Cat");
    let category_id = create_category(&app, &category_name).await;
    let prefix = unique_name("RepoFilter");
    let first = repository
        .insert(&product(
            &unique_name("F1").replace(' ', "-"),
            &format!("{prefix} One"),
            category_id,
        ))
        .await
        .expect("insert");
    let second = repository
        .insert(&product(
            &unique_name("F2").replace(' ', "-"),
            &format!("{prefix} Two"),
            category_id,
        ))
        .await
        .expect("insert");
    repository
        .insert(&product(
            &unique_name("F3").replace(' ', "-"),
            &format!("{prefix} Three"),
            category_id,
        ))
        .await
        .expect("insert");

    let (rows, total) = repository
        .list_with_filters(ProductListFilters {
            search: Some(prefix.clone()),
            category_id: Some(category_id),
            active: Some(true),
            composite: Some(false),
            low_stock_ids: None,
            page: 0,
            size: 2,
            order_by: "name".into(),
            order_dir: "asc".into(),
        })
        .await
        .expect("list");
    assert_eq!(total, 3);
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row.category_name == category_name));

    let (order_rows, order_total) = repository
        .list_for_order(ProductOrderFilters {
            search: Some(prefix.clone()),
            category_id: Some(category_id),
            composite: Some(false),
            product_ids_filter: Some(([first.id()].into_iter().collect(), true)),
            page: 0,
            size: 10,
        })
        .await
        .expect("order list");
    assert_eq!(order_total, 1);
    assert_eq!(order_rows[0].product.id(), first.id());

    // Add stock for the second product so low-stock and stock queries have data.
    let warehouse_id = create_warehouse(&app).await;
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({
            "items": [{ "productId": second.id().to_string(), "quantity": 3 }]
        }))
        .await
        .assert_created();

    let low_stock = repository.find_low_stock_product_ids().await.expect("low stock");
    assert!(low_stock.contains(&second.id()));
    assert!(!low_stock.contains(&first.id()));
    let product_low = repository
        .find_low_stock_ids_for_products(&[first.id(), second.id()])
        .await
        .expect("low subset");
    assert_eq!(product_low, [second.id()].into_iter().collect());

    let stocks = repository
        .find_stock_by_product_id(second.id())
        .await
        .expect("stock records");
    assert_eq!(stocks.len(), 1);
    assert_eq!(stocks[0].warehouse_id, warehouse_id);
    assert_eq!(stocks[0].quantity, dec("3"));
    assert!(stocks[0].warehouse_exists);

    let referenced = repository
        .find_external_reference_ids(&[first.id(), second.id()])
        .await
        .expect("references");
    assert!(referenced.contains(&second.id()));
    assert!(!referenced.contains(&first.id()));
    let deletable = repository
        .find_ids_with_references(&[first.id(), second.id()])
        .await
        .expect("deletable references");
    assert!(deletable.contains(&second.id()));

    let error = repository
        .delete(second.id())
        .await
        .expect_err("stocked product cannot be deleted");
    assert!(matches!(error, ProductError::HasAssociatedRecords(_)));
}

#[laravel::test]
async fn generates_codes_and_resolves_categories_price_types_and_settings(app: Application) {
    let repository = PostgresProductRepository::new();
    let category_id = create_category(&app, &unique_name("Meta Cat")).await;
    let price_type_id = create_price_type(&app, &unique_name("Meta PT")).await;

    let code1 = repository.generate_next_code().await.expect("code1");
    let code2 = repository.generate_next_code().await.expect("code2");
    assert!(code1.starts_with("PRD-"));
    assert_ne!(code1, code2);

    let category_name = repository.category_name(category_id).await.expect("category name");
    assert!(category_name.is_some());
    assert_eq!(
        repository.require_category(category_id).await.expect("require cat"),
        category_name.expect("name")
    );
    let missing = Uuid::new_v4();
    assert!(matches!(
        repository.require_category(missing).await.expect_err("missing cat"),
        ProductError::CategoryNotFound(id) if id == missing
    ));

    assert!(
        repository
            .price_type_name(price_type_id)
            .await
            .expect("price type name")
            .is_some()
    );
    repository
        .require_price_type(price_type_id)
        .await
        .expect("require price type");
    assert!(matches!(
        repository.require_price_type(missing).await.expect_err("missing pt"),
        ProductError::PriceTypeNotFound(id) if id == missing
    ));
    let existing = repository
        .existing_price_type_ids(&[price_type_id, missing])
        .await
        .expect("existing");
    assert_eq!(existing, [price_type_id].into_iter().collect());

    assert!(repository.company_units_enabled().await.expect("units"));
    assert!(repository.company_sell_by_lot_enabled().await.expect("lots"));
    assert!(repository.is_unit_enabled("UNIT").await.expect("unit"));
    assert!(repository.is_unit_enabled("kg").await.expect("kg"));
    assert!(!repository.is_unit_enabled("UNKNOWN_UNIT").await.expect("unknown"));
}
