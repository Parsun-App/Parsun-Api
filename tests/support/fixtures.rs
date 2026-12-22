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

pub async fn seed_stock_for_all_warehouses(product_id: Uuid, quantity: f64) {
    let quantity_text = format!("{quantity:.4}");
    laravel::db::query!(
        "INSERT INTO warehouse_stock
         (id, warehouse_id, product_id, quantity, reserved, last_movement_at, updated_at,
          minimum_stock, company_id)
         SELECT gen_random_uuid(), w.id, {product_id}, {quantity_text}::text::numeric, 0,
                CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, 0,
                '92000000-0000-0000-0000-000000000001'
         FROM warehouses w
         ON CONFLICT (warehouse_id, product_id) DO NOTHING"
    )
    .insert()
    .await
    .expect("seed stock");
}
