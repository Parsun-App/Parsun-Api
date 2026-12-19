use app::features::sales::quotes::{
    domain::{
        entity::{
            quote::{Quote, QuoteListFilters},
            quote_allocation::QuoteAllocation,
            quote_line::QuoteLine,
        },
        repository::quote_repository::QuoteRepository,
    },
    infrastructure::persistence::adapters::postgres_quote_repository_adapter::PostgresQuoteRepositoryAdapter,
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

async fn create_customer(app: &Application) -> Uuid {
    let warehouse = app
        .post("/api/warehouses")
        .token(admin_token())
        .json(json!({
            "code": format!("W{}", &Uuid::new_v4().simple().to_string()[..8]),
            "name": unique_name("Warehouse"),
            "address": "Addr"
        }))
        .await;
    warehouse.assert_created();
    let warehouse_id = warehouse.json()["id"].as_str().expect("id").to_owned();
    let response = app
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
            "warehouseIds": [warehouse_id]
        }))
        .await;
    response.assert_created();
    Uuid::parse_str(response.json()["id"].as_str().expect("id")).expect("uuid")
}

#[laravel::test]
async fn saves_reloads_lists_and_deletes_quote(app: Application) {
    let customer_id = create_customer(&app).await;
    let category_id = create_category(&app, &unique_name("AdapterCategory")).await;
    let product = app
        .post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": format!("P{}", &Uuid::new_v4().simple().to_string()[..8]),
            "name": unique_name("AdapterProduct"),
            "categoryId": category_id
        }))
        .await;
    product.assert_created();
    let product_id = Uuid::parse_str(product.json()["id"].as_str().expect("id")).expect("uuid");
    let warehouse = app
        .post("/api/warehouses")
        .token(admin_token())
        .json(json!({
            "code": format!("W{}", &Uuid::new_v4().simple().to_string()[..8]),
            "name": unique_name("AdapterWarehouse"),
            "address": "Addr"
        }))
        .await;
    warehouse.assert_created();
    let warehouse_id = Uuid::parse_str(warehouse.json()["id"].as_str().expect("id")).expect("uuid");

    let repository = PostgresQuoteRepositoryAdapter::new();
    let year = 2031;
    let sequence = repository.next_sequence_for_year(year).await.expect("sequence");
    assert!(sequence >= 1);
    let mut line = QuoteLine::create(
        product_id,
        "Adapter Product".into(),
        "ADP-1".into(),
        Some(category_id),
        2.0,
        15.0,
    );
    line.add_allocation(QuoteAllocation::create(
        product_id,
        warehouse_id,
        "Adapter Warehouse".into(),
        2.0,
    ));
    let quote = Quote::create(
        format!("PRE-{year}-{sequence:04}"),
        customer_id,
        "Adapter Customer".into(),
        unique_rif().replace('0', "9"),
        Some(Uuid::nil()),
        Some("Tester".into()),
        Some("2027-01-01".into()),
        Some("Notes".into()),
        vec![line],
    )
    .expect("quote");

    let saved = repository.save(&quote).await.expect("saved");
    assert_eq!(saved.id(), quote.id());
    assert_eq!(saved.lines().len(), 1);
    assert_eq!(saved.lines()[0].allocations().len(), 1);

    let found = repository.find_by_id(saved.id()).await.expect("query").expect("found");
    assert_eq!(found.quote_number(), quote.quote_number());
    assert_eq!(found.subtotal(), 30.0);
    assert_eq!(found.lines()[0].category_id(), Some(category_id));

    let filters = QuoteListFilters {
        date_from: None,
        date_to: None,
        customer_id: Some(customer_id),
        status: Some("DRAFT".into()),
        product_id: Some(product_id),
        category_id: Some(category_id),
        search: Some("PRE-".into()),
        page: 0,
        size: 10,
        order_by: "createdAt".into(),
        order_dir: "desc".into(),
        eligible_for_deletion_only: false,
        require_stock_assigned_customer_draft: false,
    };
    let (rows, total) = repository.find_page(&filters).await.expect("page");
    assert!(total >= 1);
    assert!(rows.iter().any(|row| row.id == saved.id()));

    repository.delete(saved.id()).await.expect("delete");
    assert!(repository.find_by_id(saved.id()).await.expect("query").is_none());
    assert!(!repository.is_linked_to_invoice(saved.id()).await.expect("linked"));
}
