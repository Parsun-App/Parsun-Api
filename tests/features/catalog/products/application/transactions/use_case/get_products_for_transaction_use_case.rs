use std::collections::HashSet;

use app::features::catalog::products::application::transactions::use_case::GetProductsForTransactionUseCase;
use app::features::catalog::products::domain::entity::product::Product;
use app::features::catalog::products::domain::exceptions::ProductError;
use app::features::catalog::products::domain::repository::StockRecord;
use app::features::catalog::products::domain::valueobjects::product_price::ProductPrice;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::products::domain::repository::product_repository::FakeProductRepository;

fn dec(value: &str) -> Decimal {
    value.parse::<Decimal>().expect("decimal")
}

fn stocked_product(category_id: Uuid, code: &str, name: &str, price_type_id: Uuid) -> Product {
    let mut product = Product::create(
        Some(code),
        Some(name),
        None,
        Some(category_id),
        false,
        None,
        false,
        None,
        None,
        Some(dec("5")),
    )
    .expect("product");
    product.set_product_prices(vec![
        ProductPrice::create(Some(price_type_id), Some(dec("9.99")), None).expect("price"),
    ]);
    product
}

#[tokio::test]
async fn rejects_empty_customer_list() {
    let repository = FakeProductRepository::new();
    let use_case = GetProductsForTransactionUseCase::new(repository);
    let error = use_case
        .execute(Vec::new(), None, None, None, None, 0, 20)
        .await
        .expect_err("no customers");
    assert!(matches!(error, ProductError::CustomerNotFound(_)));
}

#[tokio::test]
async fn rejects_unknown_customer() {
    let repository = FakeProductRepository::new();
    let use_case = GetProductsForTransactionUseCase::new(repository);
    let error = use_case
        .execute_single(Uuid::new_v4(), None, None, None, None, 0, 20)
        .await
        .expect_err("unknown customer");
    assert!(matches!(error, ProductError::CustomerNotFound(_)));
}

#[tokio::test]
async fn lists_products_for_transaction_with_customer_price_and_accessible_stock() {
    let repository = FakeProductRepository::new();
    let category_id = Uuid::new_v4();
    repository.add_category(category_id, "Alimentos");
    let price_type_id = Uuid::new_v4();
    let customer_id = Uuid::new_v4();
    repository.set_customer_price_type(customer_id, Some(price_type_id));
    let allowed_warehouse = Uuid::new_v4();
    let hidden_warehouse = Uuid::new_v4();
    repository.set_accessible_warehouses(customer_id, HashSet::from([allowed_warehouse]));

    let product = stocked_product(category_id, "TX-1", "Available", price_type_id);
    let product_id = product.id();
    repository.add_product(product);
    repository.set_available_products(HashSet::from([product_id]));
    repository.set_stock(
        product_id,
        vec![
            StockRecord {
                warehouse_id: allowed_warehouse,
                warehouse_code: Some("W-1".into()),
                warehouse_name: "Allowed".into(),
                warehouse_exists: true,
                quantity: dec("10"),
                reserved: dec("1"),
                available: dec("9"),
                minimum_stock: dec("0"),
                last_movement_at: None,
            },
            StockRecord {
                warehouse_id: hidden_warehouse,
                warehouse_code: Some("W-2".into()),
                warehouse_name: "Hidden".into(),
                warehouse_exists: true,
                quantity: dec("7"),
                reserved: dec("0"),
                available: dec("7"),
                minimum_stock: dec("0"),
                last_movement_at: None,
            },
            StockRecord {
                warehouse_id: Uuid::new_v4(),
                warehouse_code: None,
                warehouse_name: "Deleted".into(),
                warehouse_exists: false,
                quantity: dec("4"),
                reserved: dec("0"),
                available: dec("4"),
                minimum_stock: dec("0"),
                last_movement_at: None,
            },
        ],
    );
    let use_case = GetProductsForTransactionUseCase::new(repository.clone());

    let response = use_case
        .execute_single(customer_id, None, Some(category_id), Some(false), Some(true), 0, 20)
        .await
        .expect("transaction products");

    assert_eq!(response.total_elements, 1);
    let item = &response.content[0];
    assert_eq!(item.code, "TX-1");
    assert_eq!(item.customer_price, Some(dec("9.99")));
    assert_eq!(item.total_stock, dec("10"));
    assert_eq!(item.stock.len(), 1);
    assert_eq!(item.stock[0].warehouse_id, allowed_warehouse.to_string());
    assert_eq!(item.stock[0].available, dec("9"));
    let call = repository.order_calls().last().expect("call").clone();
    assert_eq!(call.product_ids_filter.expect("filter").1, true);
}

#[tokio::test]
async fn excludes_available_products_when_with_stock_false_and_falls_back_to_purchase_price() {
    let repository = FakeProductRepository::new();
    let category_id = Uuid::new_v4();
    repository.add_category(category_id, "Alimentos");
    let price_type_id = Uuid::new_v4();
    let customer_id = Uuid::new_v4();
    repository.set_customer_price_type(customer_id, Some(price_type_id));
    repository.set_accessible_warehouses(customer_id, HashSet::new());

    let product = stocked_product(category_id, "TX-2", "No match", Uuid::new_v4());
    let product_id = product.id();
    repository.add_product(product);
    repository.set_available_products(HashSet::from([product_id]));
    let use_case = GetProductsForTransactionUseCase::new(repository.clone());

    let response = use_case
        .execute_single(customer_id, Some("  No  ".into()), None, None, Some(false), 0, 20)
        .await
        .expect("products");

    assert_eq!(response.total_elements, 0);
    assert!(response.content.is_empty());
    let call = repository.order_calls().last().expect("call").clone();
    assert_eq!(call.product_ids_filter.expect("filter").1, false);
}

#[tokio::test]
async fn empty_available_set_does_not_filter_when_with_stock_disabled() {
    let repository = FakeProductRepository::new();
    let category_id = Uuid::new_v4();
    repository.add_category(category_id, "Alimentos");
    let customer_id = Uuid::new_v4();
    repository.set_customer_price_type(customer_id, None);
    let product = stocked_product(category_id, "TX-3", "No price", Uuid::new_v4());
    repository.add_product(product);
    repository.set_available_products(HashSet::new());
    let use_case = GetProductsForTransactionUseCase::new(repository.clone());

    let response = use_case
        .execute_single(customer_id, None, None, None, Some(false), 0, 20)
        .await
        .expect("products");
    assert_eq!(response.total_elements, 1);
    assert_eq!(response.content[0].customer_price, Some(dec("5")));
    let call = repository.order_calls().last().expect("call").clone();
    assert!(call.product_ids_filter.is_none());
}

#[tokio::test]
async fn without_with_stock_flag_does_not_filter_availability() {
    let repository = FakeProductRepository::new();
    let category_id = Uuid::new_v4();
    repository.add_category(category_id, "Alimentos");
    let customer_id = Uuid::new_v4();
    repository.set_customer_price_type(customer_id, None);
    let product = stocked_product(category_id, "TX-4", "Unfiltered", Uuid::new_v4());
    let product_id = product.id();
    repository.add_product(product);
    repository.set_available_products(HashSet::from([product_id]));
    let use_case = GetProductsForTransactionUseCase::new(repository.clone());

    let response = use_case
        .execute_single(customer_id, None, None, None, None, 0, 20)
        .await
        .expect("products");
    assert_eq!(response.total_elements, 1);
    let call = repository.order_calls().last().expect("call").clone();
    assert!(call.product_ids_filter.is_none());
}
