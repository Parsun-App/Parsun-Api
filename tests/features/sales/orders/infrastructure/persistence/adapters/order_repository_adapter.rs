use app::features::sales::orders::{
    domain::{
        entity::{
            order::{Order, OrderListFilters},
            order_line::OrderLine,
            order_line_allocation::OrderLineAllocation,
        },
        repository::order_repository::OrderRepository,
    },
    infrastructure::persistence::adapters::order_repository_adapter::OrderRepositoryAdapter,
};
use laravel::testing::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::support::auth::admin_token;
use crate::support::fixtures::{create_category, unique_name};

fn unique_rif() -> String {
    let digits = (Uuid::new_v4().as_u128() % 100_000_000) as u32;
    format!("J-{digits:08}-0")
}

fn unique_code(prefix: &str) -> String {
    format!("{prefix}{}", &Uuid::new_v4().simple().to_string()[..8])
}

#[laravel::test]
async fn saves_reloads_lists_and_deletes_order(app: Application) {
    let warehouse = app
        .post("/api/warehouses")
        .token(admin_token())
        .json(json!({
            "code": unique_code("W"),
            "name": unique_name("Warehouse"),
            "address": "Addr"
        }))
        .await;
    warehouse.assert_created();
    let warehouse_id = Uuid::parse_str(warehouse.json()["id"].as_str().expect("id")).expect("uuid");

    let customer = app
        .post("/api/customers")
        .token(admin_token())
        .json(json!({
            "legalName": unique_name("Customer"),
            "type": "BUSINESS",
            "rif": unique_rif(),
            "alias": "Customer",
            "creditDays": 30,
            "creditLimit": 1000,
            "active": true,
            "notes": "Test customer",
            "addresses": [{ "address": "Main", "billing": true, "active": true }],
            "warehouseIds": [warehouse_id.to_string()]
        }))
        .await;
    customer.assert_created();
    let customer_id = Uuid::parse_str(customer.json()["id"].as_str().expect("id")).expect("uuid");

    let category_id = create_category(&app, &unique_name("OrderAdapterCategory")).await;
    let product = app
        .post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": unique_code("P"),
            "name": unique_name("OrderAdapterProduct"),
            "categoryId": category_id
        }))
        .await;
    product.assert_created();
    let product_id = Uuid::parse_str(product.json()["id"].as_str().expect("id")).expect("uuid");

    let repository = OrderRepositoryAdapter::new();
    let year = 2032;
    let sequence = repository.next_sequence_for_year(year).await.expect("sequence");
    let line = OrderLine::create(
        product_id,
        "Adapter Product".into(),
        "ADP-1".into(),
        Some(category_id),
        2.0,
        12.5,
        false,
        None,
        None,
        2.0,
        vec![OrderLineAllocation::create(warehouse_id, 2.0)],
    );
    let order = Order::create(
        format!("ORD-{year}-{sequence:05}"),
        customer_id,
        "Adapter Customer".into(),
        "J-12345678-9".into(),
        Some(Uuid::nil()),
        Some("Tester".into()),
        Some("Notes".into()),
        vec![line],
    )
    .expect("order");

    let saved = repository.save(&order).await.expect("saved");
    assert_eq!(saved.id(), order.id());
    assert_eq!(saved.lines()[0].allocations().len(), 1);

    let found = repository.find_by_id(saved.id()).await.expect("query").expect("found");
    assert_eq!(found.order_number(), order.order_number());
    assert_eq!(found.subtotal(), 25.0);
    assert_eq!(found.lines()[0].category_id(), Some(category_id));

    let filters = OrderListFilters {
        date_from: None,
        date_to: None,
        customer_id: Some(customer_id),
        status: Some("DRAFT".into()),
        product_id: Some(product_id),
        category_id: Some(category_id),
        search: Some("ORD-".into()),
        page: 0,
        size: 10,
        order_by: "createdAt".into(),
        order_dir: "desc".into(),
        require_stock_assigned_customer_draft: false,
    };
    let (rows, total) = repository.find_page(&filters).await.expect("page");
    assert!(total >= 1);
    assert!(rows.iter().any(|row| row.id == saved.id()));

    repository.delete_by_id(saved.id()).await.expect("delete");
    assert!(repository.find_by_id(saved.id()).await.expect("query").is_none());
}
