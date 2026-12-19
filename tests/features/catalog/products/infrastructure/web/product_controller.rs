use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_token, operator_token};
use crate::support::fixtures::{create_category, create_price_type, unique_name};

async fn create_product_http(app: &Application, category_id: Uuid, code: &str, name: &str) -> Uuid {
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

async fn create_warehouse_http(app: &Application) -> Uuid {
    let response = app
        .post("/api/warehouses")
        .token(admin_token())
        .json(json!({
            "code": unique_name("WH").replace(' ', "-"),
            "name": unique_name("Warehouse"),
            "address": "Calle 1"
        }))
        .await;
    response.assert_created();
    response.json()["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("warehouse id")
}

async fn stock_entry(app: &Application, warehouse_id: Uuid, product_id: Uuid, quantity: i64) {
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({
            "items": [{
                "productId": product_id.to_string(),
                "quantity": quantity
            }]
        }))
        .await
        .assert_created();
}

#[laravel::test]
async fn product_endpoints_require_authentication(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/products").await.assert_unauthorized();
    app.post("/api/products")
        .json(json!({ "name": "x" }))
        .await
        .assert_unauthorized();
    app.get("/api/products/low-stock").await.assert_unauthorized();
    app.get(&format!("/api/products/{id}")).await.assert_unauthorized();
    app.put(&format!("/api/products/{id}"))
        .json(json!({ "name": "x" }))
        .await
        .assert_unauthorized();
    app.delete(&format!("/api/products/{id}")).await.assert_unauthorized();
    app.get(&format!("/api/products/{id}/stock"))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/products/{id}/photo"))
        .attach("file", Attachment::from_data(b"bytes".to_vec(), "photo.png"))
        .await
        .assert_unauthorized();
    app.delete(&format!("/api/products/{id}/photo"))
        .await
        .assert_unauthorized();
    app.get("/api/reports/inventory/commercial-catalog/pdf")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn operator_token_is_forbidden_from_product_listing(app: Application) {
    app.get("/api/products")
        .token(operator_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn creates_product_persists_it_and_returns_detail(app: Application) {
    let category_name = unique_name("Prod Category");
    let category_id = create_category(&app, &category_name).await;
    let price_type_name = unique_name("Prod Price Type");
    let price_type_id = create_price_type(&app, &price_type_name).await;
    let code = unique_name("SKU").replace(' ', "-").to_uppercase();
    let name = unique_name("Product");

    let response = app
        .post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": format!("  {code}  "),
            "name": name,
            "description": "A test product",
            "categoryId": category_id.to_string(),
            "purchasePrice": 12.5,
            "productPrices": [{
                "priceTypeId": price_type_id.to_string(),
                "price": 15.75,
                "profitMargin": 20
            }]
        }))
        .await;

    response
        .assert_created()
        .assert_json_path("code", code.clone())
        .assert_json_path("name", name.clone())
        .assert_json_path("description", "A test product")
        .assert_json_path("categoryId", category_id.to_string())
        .assert_json_path("categoryName", category_name)
        .assert_json_path("active", true)
        .assert_json_path("deletable", true)
        .assert_json_path("baseUnit", "UNIT")
        .assert_json_path("sellByLot", false)
        .assert_json_count_at("components", 0)
        .assert_json_count_at("productPrices", 1);
    let body = response.json();
    let id = body["id"].as_str().expect("product id").to_owned();
    assert_eq!(body["productPrices"][0]["priceTypeName"], price_type_name);
    assert_eq!(body["productPrices"][0]["price"], 15.75);

    app.assert_database_has(
        "products",
        json!({
            "id": id,
            "code": code,
            "name": name,
            "category_id": category_id.to_string(),
            "active": true,
            "base_unit": "UNIT"
        }),
    )
    .await;
    app.assert_database_has(
        "product_prices",
        json!({
            "product_id": id,
            "price_type_id": price_type_id.to_string()
        }),
    )
    .await;
}

#[laravel::test]
async fn creates_product_with_generated_code(app: Application) {
    let category_id = create_category(&app, &unique_name("Auto Cat")).await;
    let name = unique_name("Auto Code Product");

    let response = app
        .post("/api/products")
        .token(admin_token())
        .json(json!({
            "name": name,
            "categoryId": category_id.to_string()
        }))
        .await;
    response.assert_created();
    assert!(response.json()["code"].as_str().expect("code").starts_with("PRD-"));
}

#[laravel::test]
async fn creates_composite_product_with_components(app: Application) {
    let category_id = create_category(&app, &unique_name("Kit Cat")).await;
    let component_code = unique_name("COMP").replace(' ', "-");
    let component_id = create_product_http(&app, category_id, &component_code, &unique_name("Component")).await;
    let kit_code = unique_name("KIT").replace(' ', "-");

    let response = app
        .post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": kit_code,
            "name": unique_name("Kit"),
            "categoryId": category_id.to_string(),
            "composite": true,
            "components": [{
                "componentProductId": component_id.to_string(),
                "quantity": 2.5
            }]
        }))
        .await;

    response
        .assert_created()
        .assert_json_path("composite", true)
        .assert_json_count_at("components", 1)
        .assert_json_path("components.0.componentProductId", component_id.to_string())
        .assert_json_path("components.0.componentProductCode", component_code.to_uppercase())
        .assert_json_path("components.0.quantity", 2.5);
    let id = response.json()["id"].as_str().expect("id").to_owned();
    app.assert_database_has(
        "product_components",
        json!({
            "parent_product_id": id,
            "component_product_id": component_id.to_string()
        }),
    )
    .await;
}

#[laravel::test]
async fn rejects_invalid_product_creation(app: Application) {
    let category_id = create_category(&app, &unique_name("Invalid Cat")).await;
    let price_type_id = create_price_type(&app, &unique_name("Invalid PT")).await;

    app.post("/api/products")
        .token(admin_token())
        .json(json!({ "name": "No category" }))
        .await
        .assert_bad_request();

    app.post("/api/products")
        .token(admin_token())
        .json(json!({ "name": "   ", "categoryId": category_id.to_string() }))
        .await
        .assert_bad_request();

    app.post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": unique_name("Missing Cat Code"),
            "name": "Missing category",
            "categoryId": Uuid::new_v4().to_string()
        }))
        .await
        .assert_not_found();

    app.post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": unique_name("Missing PT"),
            "name": "Missing price type",
            "categoryId": category_id.to_string(),
            "productPrices": [{
                "priceTypeId": Uuid::new_v4().to_string(),
                "price": 10
            }]
        }))
        .await
        .assert_not_found();

    app.post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": unique_name("Bad Price"),
            "name": "Negative price",
            "categoryId": category_id.to_string(),
            "productPrices": [{
                "priceTypeId": price_type_id.to_string(),
                "price": -1
            }]
        }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn rejects_duplicate_product_code_and_invalid_components(app: Application) {
    let category_id = create_category(&app, &unique_name("Dup Cat")).await;
    let code = unique_name("DUP").replace(' ', "-");
    create_product_http(&app, category_id, &code, &unique_name("First")).await;

    app.post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": code,
            "name": unique_name("Second"),
            "categoryId": category_id.to_string()
        }))
        .await
        .assert_status(409);

    let component_code = unique_name("CMP").replace(' ', "-");
    let component_id = create_product_http(&app, category_id, &component_code, &unique_name("Comp")).await;
    let composite_code = unique_name("CMPOSITE").replace(' ', "-");
    let composite_id = create_product_http(&app, category_id, &composite_code, &unique_name("Composite")).await;
    // Upgrade one product to composite through the update endpoint.
    app.put(&format!("/api/products/{composite_id}"))
        .token(admin_token())
        .json(json!({
            "name": unique_name("Composite"),
            "categoryId": category_id.to_string(),
            "composite": true,
            "components": [{
                "componentProductId": component_id.to_string(),
                "quantity": 1
            }]
        }))
        .await
        .assert_ok()
        .assert_json_path("composite", true);

    app.post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": unique_name("BADKIT").replace(' ', "-"),
            "name": unique_name("Bad Kit"),
            "categoryId": category_id.to_string(),
            "composite": true,
            "components": [{
                "componentProductId": composite_id.to_string(),
                "quantity": 1
            }]
        }))
        .await
        .assert_status(409);

    app.post("/api/products")
        .token(admin_token())
        .json(json!({
            "code": unique_name("DUPKIT").replace(' ', "-"),
            "name": unique_name("Dup Kit"),
            "categoryId": category_id.to_string(),
            "composite": true,
            "components": [
                { "componentProductId": component_id.to_string(), "quantity": 1 },
                { "componentProductId": component_id.to_string(), "quantity": 2 }
            ]
        }))
        .await
        .assert_status(409);
}

#[laravel::test]
async fn lists_products_with_filters_and_pagination(app: Application) {
    let category_id = create_category(&app, &unique_name("List Cat")).await;
    let prefix = unique_name("ListFilter").replace(' ', "-");
    let first_code = format!("{prefix}-1");
    let second_code = format!("{prefix}-2");
    let first_id = create_product_http(&app, category_id, &first_code, &format!("{prefix} One")).await;
    create_product_http(&app, category_id, &second_code, &format!("{prefix} Two")).await;

    app.get(&format!(
        "/api/products?search={prefix}&categoryId={category_id}&page=0&size=1"
    ))
    .token(admin_token())
    .await
    .assert_ok()
    .assert_json_path("totalElements", 2)
    .assert_json_path("totalPages", 2)
    .assert_json_path("size", 1)
    .assert_json_count_at("content", 1)
    .assert_json_path("content.0.id", first_id.to_string());

    let response = app
        .get(&format!("/api/products?search={prefix}&orderBy=code&orderDir=desc"))
        .token(admin_token())
        .await;
    response.assert_ok().assert_json_path("totalElements", 2);
    assert_eq!(response.json()["content"][0]["code"], second_code.to_uppercase());
}

#[laravel::test]
async fn ranks_products_starting_with_search_term_first(app: Application) {
    let category_id = create_category(&app, &unique_name("Rank Cat")).await;
    let token = format!("motor{}", Uuid::new_v4().simple());
    let prefix_id = create_product_http(
        &app,
        category_id,
        &unique_name("RANK-A").replace(' ', "-"),
        &format!("{token} universal"),
    )
    .await;
    let contains_id = create_product_http(
        &app,
        category_id,
        &unique_name("RANK-B").replace(' ', "-"),
        &format!("adaptador {token}"),
    )
    .await;

    let response = app
        .get(&format!(
            "/api/products?search={token}&categoryId={category_id}&orderBy=name&orderDir=asc"
        ))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_json_path("totalElements", 2)
        .assert_json_path("content.0.id", prefix_id.to_string())
        .assert_json_path("content.1.id", contains_id.to_string());
}

#[laravel::test]
async fn lists_deletable_products_with_delete_action_and_low_stock(app: Application) {
    let category_id = create_category(&app, &unique_name("Action Cat")).await;
    let prefix = unique_name("Action").replace(' ', "-");
    let product_id = create_product_http(&app, category_id, &format!("{prefix}-1"), &format!("{prefix} One")).await;
    let warehouse_id = create_warehouse_http(&app).await;
    stock_entry(&app, warehouse_id, product_id, 3).await;

    let response = app
        .get(&format!("/api/products?search={prefix}&action=DELETE"))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_json_path("totalElements", 0)
        .assert_json_count_at("content", 0);

    let response = app
        .get(&format!("/api/products/low-stock?search={prefix}"))
        .token(admin_token())
        .await;
    response
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", product_id.to_string())
        .assert_json_path("content.0.lowStock", true);
}

#[laravel::test]
async fn gets_product_by_id_and_rejects_missing_or_invalid_ids(app: Application) {
    let category_id = create_category(&app, &unique_name("Get Cat")).await;
    let code = unique_name("GET").replace(' ', "-");
    let name = unique_name("Get Product");
    let id = create_product_http(&app, category_id, &code, &name).await;

    app.get(&format!("/api/products/{id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({ "id": id.to_string(), "code": code.to_uppercase(), "name": name, "active": true }));

    app.get(&format!("/api/products/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get("/api/products/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn updates_product_persists_changes_and_validates(app: Application) {
    let category_id = create_category(&app, &unique_name("Update Cat")).await;
    let other_category = create_category(&app, &unique_name("Other Cat")).await;
    let price_type_id = create_price_type(&app, &unique_name("Update PT")).await;
    let code = unique_name("UPD").replace(' ', "-");
    let id = create_product_http(&app, category_id, &code, &unique_name("Before")).await;
    let updated_name = unique_name("After");

    let response = app
        .put(&format!("/api/products/{id}"))
        .token(admin_token())
        .json(json!({
            "name": updated_name,
            "description": "Updated description",
            "categoryId": other_category.to_string(),
            "purchasePrice": 22.5,
            "active": false,
            "productPrices": [{
                "priceTypeId": price_type_id.to_string(),
                "price": 30,
                "profitMargin": 10
            }]
        }))
        .await;
    response
        .assert_ok()
        .assert_json_path("name", updated_name.clone())
        .assert_json_path("description", "Updated description")
        .assert_json_path("categoryId", other_category.to_string())
        .assert_json_path("active", false)
        .assert_json_path("purchasePrice", 22.5)
        .assert_json_count_at("productPrices", 1);

    app.assert_database_has(
        "products",
        json!({
            "id": id.to_string(),
            "name": updated_name,
            "category_id": other_category.to_string(),
            "active": false
        }),
    )
    .await;

    app.put(&format!("/api/products/{id}"))
        .token(admin_token())
        .json(json!({ "name": "Missing category" }))
        .await
        .assert_bad_request();

    app.put(&format!("/api/products/{}", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({
            "name": "Missing product",
            "categoryId": category_id.to_string()
        }))
        .await
        .assert_not_found();

    app.put("/api/products/not-a-uuid")
        .token(admin_token())
        .json(json!({ "name": "x", "categoryId": category_id.to_string() }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn updates_lot_configuration_through_endpoint(app: Application) {
    let category_id = create_category(&app, &unique_name("Lot Cat")).await;
    let id = create_product_http(
        &app,
        category_id,
        &unique_name("LOT").replace(' ', "-"),
        &unique_name("Lot Product"),
    )
    .await;

    app.put(&format!("/api/products/{id}"))
        .token(admin_token())
        .json(json!({
            "name": unique_name("Lot Product Updated"),
            "categoryId": category_id.to_string(),
            "sellByLot": true,
            "lotType": "box",
            "unitsPerLot": 12
        }))
        .await
        .assert_ok()
        .assert_json_path("sellByLot", true)
        .assert_json_path("lotType", "BOX")
        .assert_json_path("unitsPerLot", 12);

    app.put(&format!("/api/products/{id}"))
        .token(admin_token())
        .json(json!({
            "name": unique_name("Lot Product Updated"),
            "categoryId": category_id.to_string(),
            "sellByLot": true,
            "lotType": "UNKNOWN_LOT",
            "unitsPerLot": 12
        }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn deletes_product_and_rejects_products_with_stock(app: Application) {
    let category_id = create_category(&app, &unique_name("Delete Cat")).await;
    let deletable_id = create_product_http(
        &app,
        category_id,
        &unique_name("DEL").replace(' ', "-"),
        &unique_name("Deletable"),
    )
    .await;
    app.delete(&format!("/api/products/{deletable_id}"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.assert_database_missing("products", json!({ "id": deletable_id.to_string() }))
        .await;

    let stocked_id = create_product_http(
        &app,
        category_id,
        &unique_name("STOCKED").replace(' ', "-"),
        &unique_name("Stocked"),
    )
    .await;
    let warehouse_id = create_warehouse_http(&app).await;
    stock_entry(&app, warehouse_id, stocked_id, 5).await;
    app.delete(&format!("/api/products/{stocked_id}"))
        .token(admin_token())
        .await
        .assert_status(409);
    app.assert_database_has("products", json!({ "id": stocked_id.to_string() }))
        .await;

    app.delete(&format!("/api/products/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.delete("/api/products/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn gets_product_stock_by_warehouse(app: Application) {
    let category_id = create_category(&app, &unique_name("Stock Cat")).await;
    let id = create_product_http(
        &app,
        category_id,
        &unique_name("STK").replace(' ', "-"),
        &unique_name("Stocked Product"),
    )
    .await;
    let warehouse_id = create_warehouse_http(&app).await;
    stock_entry(&app, warehouse_id, id, 7).await;

    let response = app.get(&format!("/api/products/{id}/stock")).token(admin_token()).await;
    response
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.warehouseId", warehouse_id.to_string())
        .assert_json_path("0.quantity", 7.0);

    app.get(&format!("/api/products/{}/stock", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get("/api/products/not-a-uuid/stock")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn uploads_and_removes_product_photo(app: Application) {
    let category_id = create_category(&app, &unique_name("Photo Cat")).await;
    let id = create_product_http(
        &app,
        category_id,
        &unique_name("PIC").replace(' ', "-"),
        &unique_name("Photo Product"),
    )
    .await;

    let response = app
        .post(&format!("/api/products/{id}/photo"))
        .token(admin_token())
        .attach("file", Attachment::from_data(b"fake-png-bytes".to_vec(), "photo.png"))
        .await;
    response.assert_ok();
    let photo = response.json()["photo"].as_str().expect("photo path").to_owned();
    assert!(photo.starts_with("products/"));

    app.assert_database_has("products", json!({ "id": id.to_string(), "photo": photo }))
        .await;

    app.delete(&format!("/api/products/{id}/photo"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.assert_database_has("products", json!({ "id": id.to_string(), "photo": null }))
        .await;

    app.post(&format!("/api/products/{}/photo", Uuid::new_v4()))
        .token(admin_token())
        .attach("file", Attachment::from_data(b"bytes".to_vec(), "photo.png"))
        .await
        .assert_not_found();
}
