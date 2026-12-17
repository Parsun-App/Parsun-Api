use app::features::procurement::purchases::returns::{
    domain::{
        repository::purchase_return_repository::PurchaseReturnRepository,
        valueobjects::purchase_return_id::PurchaseReturnId,
    },
    infrastructure::persistence::adapters::postgres_purchase_return_repository::PostgresPurchaseReturnRepository,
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
    format!("{prefix}{}", &Uuid::new_v4().simple().to_string()[..10])
}

#[laravel::test]
async fn loads_lists_and_deletes_purchase_returns(app: Application) {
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
    let warehouse_id = warehouse.json()["id"].as_str().expect("id").to_owned();
    let supplier = app
        .post("/api/suppliers")
        .token(admin_token())
        .json(json!({
            "legalName": unique_name("Supplier"),
            "type": "JURIDICO",
            "rif": unique_rif(),
            "alias": "Supplier",
            "creditDays": 30,
            "creditLimit": 100000,
            "emails": [],
            "phones": [],
            "addresses": [{ "address": "Main", "billing": true, "active": true }]
        }))
        .await;
    supplier.assert_created();
    let supplier_id = supplier.json()["id"].as_str().expect("id").to_owned();
    let category_id = create_category(&app, &unique_name("ReturnAdapterCategory")).await;
    let product = app
        .post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": unique_code("P"),
            "name": unique_name("ReturnAdapterProduct"),
            "categoryId": category_id
        }))
        .await;
    product.assert_created();
    let product_id = product.json()["id"].as_str().expect("id").to_owned();
    let purchase = app
        .post("/api/purchases")
        .token(admin_token())
        .json(json!({
            "supplierId": supplier_id,
            "paymentType": "CASH",
            "issueDate": "2026-12-01",
            "lines": [{
                "productId": product_id,
                "quantity": 4,
                "unitCost": 10.0,
                "warehouseAllocations": [{ "warehouseId": warehouse_id, "quantity": 4 }]
            }]
        }))
        .await;
    purchase.assert_created();
    let purchase_id = purchase.json()["id"].as_str().expect("id").to_owned();
    app.put(&format!("/api/purchases/{purchase_id}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_ok();
    let detail = app
        .get(&format!("/api/purchases/{purchase_id}"))
        .token(admin_token())
        .await;
    detail.assert_ok();
    let line = &detail.json()["lines"][0];
    let purchase_return = app
        .post("/api/purchase-returns")
        .token(admin_token())
        .json(json!({
            "purchaseId": purchase_id,
            "returnType": "MANUAL",
            "reason": "Adapter return",
            "lines": [{
                "purchaseLineId": line["id"],
                "productId": line["productId"],
                "quantity": 2,
                "unitCost": 10.0,
                "subtotal": 20.0,
                "allocations": [{ "warehouseId": warehouse_id, "allocated": 2 }]
            }]
        }))
        .await;
    purchase_return.assert_created();
    let return_id = Uuid::parse_str(purchase_return.json()["id"].as_str().expect("id")).expect("uuid");
    let purchase_uuid = Uuid::parse_str(&purchase_id).expect("uuid");

    let repository = PostgresPurchaseReturnRepository::new();
    let found = repository
        .find_by_id(PurchaseReturnId::of(return_id))
        .await
        .expect("query")
        .expect("found");
    assert_eq!(found.reason(), "Adapter return");
    assert_eq!(found.lines().len(), 1);
    assert_eq!(found.total(), 20.0);

    let by_purchase = repository
        .find_by_purchase_id(purchase_uuid)
        .await
        .expect("by purchase");
    assert!(by_purchase.iter().any(|item| item.id().value() == return_id));

    let (rows, total) = repository
        .find_page_with_filters(
            None,
            None,
            None,
            Some(purchase_uuid),
            Some("Adapter"),
            Some("MANUAL"),
            0,
            10,
            "createdAt",
            "desc",
        )
        .await
        .expect("page");
    assert_eq!(total, 1);
    assert_eq!(rows[0].0.id().value(), return_id);
    assert_eq!(rows[0].1, 1);

    let sequence = repository.get_next_sequence_for_year(2041).await.expect("sequence");
    assert!(sequence >= 1);
    let count = repository
        .count_by_purchase_return_number(found.return_number().value())
        .await
        .expect("count");
    assert!(count >= 1);

    repository
        .delete(PurchaseReturnId::of(return_id))
        .await
        .expect("delete");
    assert!(
        repository
            .find_by_id(PurchaseReturnId::of(return_id))
            .await
            .expect("query")
            .is_none()
    );
}
