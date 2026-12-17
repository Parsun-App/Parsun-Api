use laravel::db;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_token, operator_token};

fn unique_rif() -> String {
    let n = (Uuid::new_v4().as_u128() % 100_000_000) as u32;
    format!("J-{n:08}-{}", n % 10)
}

fn payload(legal_name: &str, kind: &str, rif: &str) -> serde_json::Value {
    json!({
        "legalName": legal_name,
        "type": kind,
        "rif": rif,
        "alias": "Supplier Alias",
        "creditDays": 30,
        "creditLimit": 100,
        "notes": "Supplier notes",
        "emails": [{ "email": "Proveedor@Example.com" }],
        "phones": [{ "phone": " 555-9876 " }],
        "addresses": [{ "address": "  Street 1 ", "billing": true, "active": true }]
    })
}

async fn create_supplier(app: &Application, legal_name: &str, kind: &str, rif: &str) -> Uuid {
    let response = app
        .post("/api/suppliers")
        .token(admin_token())
        .json(payload(legal_name, kind, rif))
        .await;
    response.assert_created();
    Uuid::parse_str(response.json()["id"].as_str().expect("id")).expect("uuid")
}

async fn insert_purchase(supplier_id: Uuid) {
    let id = Uuid::new_v4();
    let number = format!("PUR-{}", &Uuid::new_v4().simple().to_string()[..8]);
    db::query!(
        "INSERT INTO purchases (id, purchase_number, supplier_id, issue_date, due_date, created_at, updated_at) \
         VALUES ({id}, {number}, {supplier_id}, CURRENT_DATE, CURRENT_DATE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await
    .expect("purchase");
}

#[laravel::test]
async fn requires_authentication_for_all_supplier_endpoints(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/suppliers").await.assert_unauthorized();
    app.get(&format!("/api/suppliers/{id}")).await.assert_unauthorized();
    app.post("/api/suppliers")
        .json(payload("X", "JURIDICO", &unique_rif()))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/suppliers/{id}"))
        .json(payload("X", "JURIDICO", &unique_rif()))
        .await
        .assert_unauthorized();
    app.delete(&format!("/api/suppliers/{id}")).await.assert_unauthorized();
}

#[laravel::test]
async fn creates_supplier_and_persists_related_records(app: Application) {
    let rif = unique_rif();
    let response = app
        .post("/api/suppliers")
        .token(admin_token())
        .json(payload("Proveedor Corp", "JURIDICO", &rif))
        .await;

    response.assert_created().assert_json(json!({
        "legalName": "Proveedor Corp",
        "alias": "Supplier Alias",
        "type": "JURIDICO",
        "rif": rif,
        "creditDays": 30
    }));
    let id = response.json()["id"].as_str().expect("id").to_owned();
    app.assert_database_has(
        "suppliers",
        json!({
            "id": id, "legal_name": "Proveedor Corp", "type": "JURIDICO", "rif": rif, "active": true
        }),
    )
    .await;
    app.assert_database_has("supplier_emails", json!({ "email": "proveedor@example.com" }))
        .await;
    app.assert_database_has("supplier_phones", json!({ "phone": "555-9876" }))
        .await;
    app.assert_database_has(
        "supplier_addresses",
        json!({ "address": "Street 1", "billing": true, "active": true }),
    )
    .await;
}

#[laravel::test]
async fn rejects_invalid_supplier_payloads(app: Application) {
    let mut missing_name = payload("Proveedor", "JURIDICO", &unique_rif());
    missing_name["legalName"] = json!(" ");
    app.post("/api/suppliers")
        .token(admin_token())
        .json(missing_name)
        .await
        .assert_bad_request();

    let mut invalid_rif = payload("Proveedor", "JURIDICO", &unique_rif());
    invalid_rif["rif"] = json!("BAD");
    app.post("/api/suppliers")
        .token(admin_token())
        .json(invalid_rif)
        .await
        .assert_bad_request();

    let mut missing_emails = payload("Proveedor", "JURIDICO", &unique_rif());
    missing_emails["emails"] = json!(null);
    app.post("/api/suppliers")
        .token(admin_token())
        .json(missing_emails)
        .await
        .assert_bad_request();

    let mut missing_phones = payload("Proveedor", "JURIDICO", &unique_rif());
    missing_phones["phones"] = json!(null);
    app.post("/api/suppliers")
        .token(admin_token())
        .json(missing_phones)
        .await
        .assert_bad_request();

    let mut empty_addresses = payload("Proveedor", "JURIDICO", &unique_rif());
    empty_addresses["addresses"] = json!([]);
    app.post("/api/suppliers")
        .token(admin_token())
        .json(empty_addresses)
        .await
        .assert_bad_request();

    let mut invalid_email = payload("Proveedor", "JURIDICO", &unique_rif());
    invalid_email["emails"] = json!([{ "email": "invalid" }]);
    app.post("/api/suppliers")
        .token(admin_token())
        .json(invalid_email)
        .await
        .assert_bad_request();

    let mut invalid_days = payload("Proveedor", "JURIDICO", &unique_rif());
    invalid_days["creditDays"] = json!(500);
    app.post("/api/suppliers")
        .token(admin_token())
        .json(invalid_days)
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn lists_suppliers_with_filters_pagination_and_delete_action(app: Application) {
    let prefix = format!("List{}", Uuid::new_v4().simple());
    let first_rif = unique_rif();
    let first_id = create_supplier(&app, &format!("{prefix} One"), "JURIDICO", &first_rif).await;
    let second_id = create_supplier(&app, &format!("{prefix} Two"), "NATURAL", &unique_rif()).await;

    app.get(&format!("/api/suppliers?search={prefix}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 2)
        .assert_json_count_at("content", 2);

    app.get(&format!("/api/suppliers?search={prefix}"))
        .token(operator_token())
        .await
        .assert_forbidden();

    app.get(&format!("/api/suppliers?search={prefix}&type=NATURAL"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", second_id.to_string());

    app.get(&format!(
        "/api/suppliers?search={prefix}&active=true&page=0&size=1&orderBy=code&orderDir=desc"
    ))
    .token(admin_token())
    .await
    .assert_ok()
    .assert_json_path("totalElements", 2)
    .assert_json_count_at("content", 1);

    app.get(&format!("/api/suppliers?search={prefix}&active=false"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 0);

    insert_purchase(first_id).await;
    app.get(&format!("/api/suppliers?search={prefix}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_fragment(json!({ "id": first_id.to_string(), "hasPurchases": true }));

    app.get(&format!("/api/suppliers?search={prefix}&action=DELETE"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", second_id.to_string());

    app.get("/api/suppliers?page=-1")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/suppliers?size=0")
        .token(admin_token())
        .await
        .assert_bad_request();

    let _ = first_rif;
}

#[laravel::test]
async fn gets_supplier_detail_and_handles_errors(app: Application) {
    let prefix = format!("Detail{}", Uuid::new_v4().simple());
    let id = create_supplier(&app, &format!("{prefix} Corp"), "JURIDICO", &unique_rif()).await;

    app.get(&format!("/api/suppliers/{id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({
            "id": id.to_string(),
            "legalName": format!("{prefix} Corp"),
            "alias": "Supplier Alias",
            "type": "JURIDICO",
            "creditDays": 30,
            "active": true,
            "deletable": true,
            "notes": "Supplier notes"
        }));

    app.get(&format!("/api/suppliers/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get("/api/suppliers/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn updates_supplier_and_validates_payload(app: Application) {
    let prefix = format!("Update{}", Uuid::new_v4().simple());
    let rif = unique_rif();
    let id = create_supplier(&app, &format!("{prefix} Corp"), "JURIDICO", &rif).await;
    let update_body = json!({
        "legalName": format!("{prefix} Updated"),
        "type": "NATURAL",
        "rif": rif,
        "alias": "Updated Alias",
        "creditDays": 45,
        "creditLimit": 250,
        "active": false,
        "notes": "Updated notes",
        "emails": [{ "email": "new@example.com" }],
        "phones": [{ "phone": "999" }],
        "addresses": [{ "address": "New Street", "billing": true, "active": true }]
    });

    app.put(&format!("/api/suppliers/{id}"))
        .token(admin_token())
        .json(update_body.clone())
        .await
        .assert_ok()
        .assert_json(json!({
            "id": id.to_string(),
            "legalName": format!("{prefix} Updated"),
            "type": "NATURAL",
            "alias": "Updated Alias",
            "creditDays": 45,
            "active": false,
            "deletable": true,
            "notes": "Updated notes"
        }));
    app.assert_database_has(
        "suppliers",
        json!({
            "id": id.to_string(), "legal_name": format!("{prefix} Updated"), "type": "NATURAL", "active": false
        }),
    )
    .await;
    app.assert_database_has(
        "supplier_addresses",
        json!({ "supplier_id": id.to_string(), "address": "New Street" }),
    )
    .await;

    let mut invalid = update_body;
    invalid["phones"] = json!([]);
    app.put(&format!("/api/suppliers/{id}"))
        .token(admin_token())
        .json(invalid)
        .await
        .assert_bad_request();

    app.put(&format!("/api/suppliers/{}", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "legalName": "X" }))
        .await
        .assert_not_found();
    app.put("/api/suppliers/not-a-uuid")
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn deletes_supplier_and_blocks_when_purchases_exist(app: Application) {
    let with_purchase = create_supplier(&app, "Purchase Corp", "JURIDICO", &unique_rif()).await;
    insert_purchase(with_purchase).await;

    app.delete(&format!("/api/suppliers/{with_purchase}"))
        .token(admin_token())
        .await
        .assert_status(409);
    app.assert_database_has("suppliers", json!({ "id": with_purchase.to_string() }))
        .await;

    let deletable = create_supplier(&app, "Delete Corp", "JURIDICO", &unique_rif()).await;
    app.delete(&format!("/api/suppliers/{deletable}"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.assert_database_missing("suppliers", json!({ "id": deletable.to_string() }))
        .await;

    app.delete(&format!("/api/suppliers/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.delete("/api/suppliers/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
}
