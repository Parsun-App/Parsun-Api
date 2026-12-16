use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_token;

pub fn unique_name(prefix: &str) -> String {
    format!("{prefix} {}", Uuid::new_v4())
}

pub async fn create_category(app: &Application, name: &str) -> Uuid {
    let response = app
        .post("/api/categories")
        .token(admin_token())
        .json(json!({ "name": name, "description": "Test fixture" }))
        .await;
    response.assert_created();
    response.json()["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("category id")
}

pub async fn create_price_type(app: &Application, name: &str) -> Uuid {
    let response = app
        .post("/api/price-types")
        .token(admin_token())
        .json(json!({ "name": name, "description": "Test fixture" }))
        .await;
    response.assert_created();
    response.json()["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("price type id")
}
