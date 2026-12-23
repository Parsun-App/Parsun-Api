use laravel::db;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_token, operator_token};

fn unique_rif() -> String {
    let n = (Uuid::new_v4().as_u128() % 100_000_000) as u32;
    format!("J-{n:08}-{}", n % 10)
}

async fn insert_warehouse(name: &str) -> Uuid {
    let id = Uuid::new_v4();
    let code = format!("W-{}", Uuid::new_v4().simple());
    let name = name.to_owned();
    db::query!("INSERT INTO warehouses (id, code, name, address) VALUES ({id}, {code}, {name}, 'Main Street')")
        .insert()
        .await
        .expect("warehouse");
    id
}

fn payload(legal_name: &str, kind: &str, rif: &str, warehouse_id: Uuid, active: bool) -> serde_json::Value {
    json!({
        "legalName": legal_name,
        "type": kind,
        "rif": rif,
        "alias": "Alias",
        "creditDays": 30,
        "creditLimit": 100,
        "active": active,
        "portalAccess": false,
        "emails": [{ "email": "Cliente@Example.com" }],
        "phones": [{ "phone": " 555-1234 " }],
        "addresses": [{ "address": "  Street 1 ", "billing": true, "active": true }],
        "warehouseIds": [warehouse_id],
        "notes": "Notes"
    })
}

async fn create_customer(
    app: &Application,
    legal_name: &str,
    kind: &str,
    rif: &str,
    warehouse_id: Uuid,
    active: bool,
) -> Uuid {
    let response = app
        .post("/api/customers")
        .token(admin_token())
        .json(payload(legal_name, kind, rif, warehouse_id, active))
        .await;
    response.assert_created();
    Uuid::parse_str(response.json()["id"].as_str().expect("id")).expect("uuid")
}

#[laravel::test]
async fn requires_authentication_for_all_customer_endpoints(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/customers").await.assert_unauthorized();
    app.get("/api/customers/picker").await.assert_unauthorized();
    app.get(&format!("/api/customers/{id}")).await.assert_unauthorized();
    app.post("/api/customers")
        .json(payload("X", "BUSINESS", &unique_rif(), id, true))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/customers/{id}"))
        .json(payload("X", "BUSINESS", &unique_rif(), id, true))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/customers/{id}/portal-password"))
        .json(json!({ "newPassword": "secret123" }))
        .await
        .assert_unauthorized();
    app.delete(&format!("/api/customers/{id}")).await.assert_unauthorized();
}

#[laravel::test]
async fn creates_customer_and_persists_related_records(app: Application) {
    let warehouse_id = insert_warehouse("Central").await;
    let rif = unique_rif();
    let response = app
        .post("/api/customers")
        .token(admin_token())
        .json(payload("Acme Corp", "BUSINESS", &rif, warehouse_id, true))
        .await;

    response.assert_created().assert_json(json!({
        "legalName": "Acme Corp",
        "type": "BUSINESS",
        "rif": rif,
        "alias": "Alias",
        "creditDays": 30,
        "active": true,
        "paymentType": "CREDIT",
        "notes": "Notes",
        "portalAccess": false
    }));
    let id = response.json()["id"].as_str().expect("id").to_owned();
    assert_eq!(response.json()["emails"][0]["email"], "cliente@example.com");
    assert_eq!(response.json()["phones"][0]["phone"], "555-1234");
    assert_eq!(response.json()["addresses"][0]["address"], "Street 1");

    app.assert_database_has(
        "customers",
        json!({
            "id": id, "legal_name": "Acme Corp", "type": "BUSINESS", "rif": rif, "active": true, "portal_access": false
        }),
    )
    .await;
    app.assert_database_has("customer_emails", json!({ "email": "cliente@example.com" }))
        .await;
    app.assert_database_has("customer_phones", json!({ "phone": "555-1234" }))
        .await;
    app.assert_database_has(
        "customer_addresses",
        json!({ "address": "Street 1", "billing": true, "active": true }),
    )
    .await;
    app.assert_database_has(
        "customer_warehouse_access",
        json!({ "warehouse_id": warehouse_id.to_string() }),
    )
    .await;
}

#[laravel::test]
async fn creates_customer_with_portal_access_and_inactive_status(app: Application) {
    let warehouse_id = insert_warehouse("Portal WH").await;
    let rif = unique_rif();
    let mut body = payload("Portal Corp", "GOVERNMENT", &rif, warehouse_id, false);
    body["portalAccess"] = json!(true);
    let response = app.post("/api/customers").token(admin_token()).json(body).await;
    response.assert_created();
    let id = Uuid::parse_str(response.json()["id"].as_str().expect("id")).expect("uuid");
    assert_eq!(response.json()["active"], false);
    assert_eq!(response.json()["portalAccess"], true);

    let password: Option<String> = db::query!("SELECT portal_password FROM customers WHERE id = {id}")
        .scalar::<String>()
        .await
        .expect("query");
    let password = password.expect("password stored");
    assert!(laravel::hash::check(&rif, &password).await);
}

#[laravel::test]
async fn rejects_duplicate_rif_and_unknown_warehouse(app: Application) {
    let warehouse_id = insert_warehouse("Dup WH").await;
    let rif = unique_rif();
    let _ = create_customer(&app, "First Corp", "BUSINESS", &rif, warehouse_id, true).await;

    app.post("/api/customers")
        .token(admin_token())
        .json(payload("Second Corp", "BUSINESS", &rif, warehouse_id, true))
        .await
        .assert_status(409);

    app.post("/api/customers")
        .token(admin_token())
        .json(payload("Third Corp", "BUSINESS", &unique_rif(), Uuid::new_v4(), true))
        .await
        .assert_not_found();
}

#[laravel::test]
async fn rejects_invalid_customer_payloads(app: Application) {
    let warehouse_id = insert_warehouse("Validation WH").await;
    let mut missing_name = payload("Acme", "BUSINESS", &unique_rif(), warehouse_id, true);
    missing_name["legalName"] = json!("  ");
    app.post("/api/customers")
        .token(admin_token())
        .json(missing_name)
        .await
        .assert_bad_request();

    let mut invalid_rif = payload("Acme", "BUSINESS", "BAD", warehouse_id, true);
    invalid_rif["rif"] = json!("BAD");
    app.post("/api/customers")
        .token(admin_token())
        .json(invalid_rif)
        .await
        .assert_bad_request();

    let mut no_addresses = payload("Acme", "BUSINESS", &unique_rif(), warehouse_id, true);
    no_addresses["addresses"] = json!([]);
    app.post("/api/customers")
        .token(admin_token())
        .json(no_addresses)
        .await
        .assert_bad_request();

    let mut no_warehouses = payload("Acme", "BUSINESS", &unique_rif(), warehouse_id, true);
    no_warehouses["warehouseIds"] = json!([]);
    app.post("/api/customers")
        .token(admin_token())
        .json(no_warehouses)
        .await
        .assert_bad_request();

    let mut invalid_email = payload("Acme", "BUSINESS", &unique_rif(), warehouse_id, true);
    invalid_email["emails"] = json!([{ "email": "invalid" }]);
    app.post("/api/customers")
        .token(admin_token())
        .json(invalid_email)
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn lists_customers_with_filters_and_pagination(app: Application) {
    let warehouse_id = insert_warehouse("List WH").await;
    let prefix = format!("List{}", Uuid::new_v4().simple());
    let rif_one = unique_rif();
    let first_id = create_customer(&app, &format!("{prefix} One"), "BUSINESS", &rif_one, warehouse_id, true).await;
    let _ = create_customer(
        &app,
        &format!("{prefix} Two"),
        "INDIVIDUAL",
        &unique_rif(),
        warehouse_id,
        true,
    )
    .await;

    app.get(&format!("/api/customers?search={prefix}"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 2)
        .assert_json_count_at("content", 2);

    app.get(&format!("/api/customers?search={prefix}&type=INDIVIDUAL"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1);

    app.get(&format!("/api/customers?rif={rif_one}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", first_id.to_string());

    let page = app
        .get(&format!(
            "/api/customers?search={prefix}&page=0&size=1&orderBy=code&orderDir=desc"
        ))
        .token(admin_token())
        .await;
    page.assert_ok()
        .assert_json_path("totalElements", 2)
        .assert_json_count_at("content", 1);

    app.get(&format!("/api/customers?search={prefix}&portalAccess=false"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 2);

    app.get("/api/customers?page=-1")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/customers?size=0")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn searches_customers_by_alias_in_list_and_picker(app: Application) {
    let warehouse_id = insert_warehouse("Alias WH").await;
    let alias_token = format!("AliasSearch{}", Uuid::new_v4().simple());
    let mut body = payload("Alias Only Corp", "BUSINESS", &unique_rif(), warehouse_id, true);
    body["alias"] = json!(alias_token);
    let response = app.post("/api/customers").token(admin_token()).json(body).await;
    response.assert_created();
    let id = Uuid::parse_str(response.json()["id"].as_str().expect("id")).expect("uuid");

    app.get(&format!("/api/customers?search={alias_token}"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", id.to_string());

    app.get(&format!("/api/customers/picker?search={alias_token}"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", id.to_string());
}

#[laravel::test]
async fn lists_deletable_customers_action_and_picker(app: Application) {
    let warehouse_id = insert_warehouse("Picker WH").await;
    let prefix = format!("Picker{}", Uuid::new_v4().simple());
    let active_id = create_customer(
        &app,
        &format!("{prefix} Active"),
        "BUSINESS",
        &unique_rif(),
        warehouse_id,
        true,
    )
    .await;
    let _inactive_id = create_customer(
        &app,
        &format!("{prefix} Inactive"),
        "BUSINESS",
        &unique_rif(),
        warehouse_id,
        false,
    )
    .await;

    app.get(&format!("/api/customers/picker?search={prefix}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", active_id.to_string());

    app.get(&format!("/api/customers?search={prefix}&action=DELETE"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 0);
}

#[laravel::test]
async fn gets_customer_detail_and_handles_errors(app: Application) {
    let warehouse_id = insert_warehouse("Detail WH").await;
    let prefix = format!("Detail{}", Uuid::new_v4().simple());
    let id = create_customer(
        &app,
        &format!("{prefix} Corp"),
        "BUSINESS",
        &unique_rif(),
        warehouse_id,
        true,
    )
    .await;

    app.get(&format!("/api/customers/{id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({
            "id": id.to_string(),
            "legalName": format!("{prefix} Corp"),
            "alias": "Alias",
            "creditDays": 30,
            "active": true,
            "paymentType": "CREDIT",
            "portalAccess": false,
            "deletable": false
        }));

    app.get(&format!("/api/customers/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get("/api/customers/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn updates_customer_and_handles_conflicts(app: Application) {
    let warehouse_id = insert_warehouse("Update WH").await;
    let prefix = format!("Update{}", Uuid::new_v4().simple());
    let rif = unique_rif();
    let id = create_customer(&app, &format!("{prefix} Corp"), "BUSINESS", &rif, warehouse_id, true).await;

    let update_body = json!({
        "legalName": format!("{prefix} Updated"),
        "type": "GOVERNMENT",
        "rif": rif,
        "alias": "Updated Alias",
        "creditDays": 45,
        "creditLimit": 250,
        "active": false,
        "portalAccess": true,
        "emails": [{ "email": "new@example.com" }],
        "phones": [{ "phone": "999" }],
        "addresses": [{ "address": "New Street", "billing": true, "active": true }],
        "notes": "Updated notes",
        "priceTypeId": null
    });
    app.put(&format!("/api/customers/{id}"))
        .token(admin_token())
        .json(update_body.clone())
        .await
        .assert_ok()
        .assert_json(json!({
            "id": id.to_string(),
            "legalName": format!("{prefix} Updated"),
            "type": "GOVERNMENT",
            "alias": "Updated Alias",
            "creditDays": 45,
            "active": false,
            "portalAccess": true,
            "notes": "Updated notes"
        }));
    app.assert_database_has("customers", json!({
        "id": id.to_string(), "legal_name": format!("{prefix} Updated"), "type": "GOVERNMENT", "active": false, "portal_access": true
    })).await;
    app.assert_database_has(
        "customer_addresses",
        json!({ "customer_id": id.to_string(), "address": "New Street" }),
    )
    .await;

    let other_rif = unique_rif();
    let _ = create_customer(
        &app,
        &format!("{prefix} Other"),
        "BUSINESS",
        &other_rif,
        warehouse_id,
        true,
    )
    .await;
    let mut conflict = update_body.clone();
    conflict["rif"] = json!(other_rif);
    app.put(&format!("/api/customers/{id}"))
        .token(admin_token())
        .json(conflict)
        .await
        .assert_status(409);

    let mut invalid = update_body;
    invalid["addresses"] = json!([]);
    app.put(&format!("/api/customers/{id}"))
        .token(admin_token())
        .json(invalid)
        .await
        .assert_bad_request();

    app.put(&format!("/api/customers/{}", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "legalName": "X" }))
        .await
        .assert_not_found();
    app.put("/api/customers/not-a-uuid")
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn changes_customer_portal_password(app: Application) {
    let warehouse_id = insert_warehouse("Password WH").await;
    let id = create_customer(&app, "Password Corp", "BUSINESS", &unique_rif(), warehouse_id, true).await;

    app.put(&format!("/api/customers/{id}/portal-password"))
        .token(admin_token())
        .json(json!({ "newPassword": "secret123" }))
        .await
        .assert_no_content();
    let hash: Option<String> = db::query!("SELECT portal_password FROM customers WHERE id = {id}")
        .scalar::<String>()
        .await
        .expect("query");
    assert!(laravel::hash::check("secret123", &hash.expect("hash")).await);

    app.put(&format!("/api/customers/{id}/portal-password"))
        .token(admin_token())
        .json(json!({ "newPassword": "123" }))
        .await
        .assert_bad_request();
    app.put(&format!("/api/customers/{}/portal-password", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "newPassword": "secret123" }))
        .await
        .assert_not_found();
}

#[laravel::test]
async fn deletes_customer_only_without_associated_records(app: Application) {
    let warehouse_id = insert_warehouse("Delete WH").await;
    let id = create_customer(&app, "Delete Corp", "BUSINESS", &unique_rif(), warehouse_id, true).await;

    app.delete(&format!("/api/customers/{id}"))
        .token(admin_token())
        .await
        .assert_status(409);

    app.delete(&format!("/api/customers/{id}/warehouses/{warehouse_id}"))
        .token(admin_token())
        .await
        .assert_no_content();

    app.delete(&format!("/api/customers/{id}"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.assert_database_missing("customers", json!({ "id": id.to_string() }))
        .await;

    app.delete(&format!("/api/customers/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.delete("/api/customers/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
}
