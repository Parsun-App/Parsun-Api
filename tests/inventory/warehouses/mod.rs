#![allow(dead_code)]

use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_token;
use crate::support::fixtures::{create_category, unique_name};

mod management;
mod reporting;
mod stock;

pub(crate) async fn create_warehouse_fixture(app: &Application, code: &str, name: &str) -> Uuid {
    let response = app
        .post("/api/warehouses")
        .token(admin_token())
        .json(json!({
            "code": code,
            "name": name,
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

pub(crate) async fn create_product_fixture(app: &Application, category_id: Uuid, code: &str, name: &str) -> Uuid {
    let response = app
        .post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": code,
            "name": name,
            "categoryId": category_id.to_string(),
            "purchasePrice": 10
        }))
        .await;
    response.assert_created();
    response.json()["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("product id")
}

pub(crate) async fn create_test_product(app: &Application, label: &str) -> Uuid {
    let category_id = create_category(app, &unique_name(&format!("{label} Cat"))).await;
    let code = unique_name(&format!("{label}SKU")).replace(' ', "-");
    create_product_fixture(app, category_id, &code, &unique_name(&format!("{label} Product"))).await
}
