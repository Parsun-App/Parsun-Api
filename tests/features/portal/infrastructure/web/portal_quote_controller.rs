use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::infrastructure::web::{create_customer, create_warehouse, login_customer, portal_fixture};
use crate::support::auth::{admin_id, admin_token};

#[laravel::test]
async fn quote_endpoints_require_portal_customer(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/portal/quotes").await.assert_unauthorized();
    app.post("/api/portal/quotes")
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/portal/quotes/{id}")).await.assert_unauthorized();
    app.put(&format!("/api/portal/quotes/{id}"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.patch(&format!("/api/portal/quotes/{id}/cancel"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/portal/quotes/{id}/convert"))
        .await
        .assert_unauthorized();
    app.get("/api/portal/quotes")
        .token(admin_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn creates_lists_updates_cancels_and_converts_quote(app: Application) {
    let fixture = portal_fixture(&app, "Quote").await;
    app.post("/api/portal/quotes")
        .token(fixture.token.clone())
        .json(json!({ "lines": [] }))
        .await
        .assert_bad_request();

    let created = app
        .post("/api/portal/quotes")
        .token(fixture.token.clone())
        .json(json!({
            "expiryDate": "2027-01-15",
            "notes": "Portal quote",
            "lines": [{ "productId": fixture.product, "quantity": 2.0, "unitPrice": 25.0 }]
        }))
        .await;
    created
        .assert_created()
        .assert_json_path("status", "CUSTOMER_DRAFT")
        .assert_json_path("subtotal", 50.0);
    let quote_id = created.json()["id"].as_str().unwrap().to_owned();

    app.get("/api/portal/quotes")
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", quote_id.clone());
    app.get("/api/portal/quotes/summary")
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json_path("pendingCount", 1)
        .assert_json_path("totalAmount", 50.0);
    app.get(&format!("/api/portal/quotes/{quote_id}"))
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json_path("id", quote_id.clone());

    app.put(&format!("/api/portal/quotes/{quote_id}"))
        .token(fixture.token.clone())
        .json(json!({
            "expiryDate": "2027-02-01",
            "notes": "Updated quote",
            "lines": [{ "productId": fixture.product, "quantity": 4.0, "unitPrice": 25.0 }]
        }))
        .await
        .assert_ok()
        .assert_json_path("subtotal", 100.0);

    app.post(&format!("/api/portal/quotes/{quote_id}/convert"))
        .token(fixture.token.clone())
        .await
        .assert_status(409);

    app.patch(&format!("/api/portal/quotes/{quote_id}/cancel"))
        .token(fixture.token.clone())
        .json(json!({ "reason": "" }))
        .await
        .assert_bad_request();
    app.patch(&format!("/api/portal/quotes/{quote_id}/cancel"))
        .token(fixture.token.clone())
        .json(json!({ "reason": "Expired" }))
        .await
        .assert_no_content();
    app.assert_database_has(
        "notifications",
        json!({
            "user_id": admin_id().to_string(),
            "type": "QUOTE_CANCELLED",
            "title_key": "notifications.quote_cancelled.title",
            "message_key": "notifications.quote_cancelled.message",
            "reference_type": "QUOTE",
            "reference_id": quote_id.clone(),
            "is_read": false
        }),
    )
    .await;

    app.post(&format!("/api/portal/quotes/{}/convert", Uuid::new_v4()))
        .token(fixture.token.clone())
        .await
        .assert_not_found();
    app.get("/api/portal/quotes/not-a-uuid")
        .token(fixture.token.clone())
        .await
        .assert_bad_request();

    let warehouse = create_warehouse(&app, "QuoteOther").await;
    let (_other, other_rif) = create_customer(&app, "QuoteOtherCustomer", true, &[warehouse]).await;
    let session = login_customer(&app, &other_rif).await;
    let other_token = session["accessToken"].as_str().unwrap().to_owned();
    app.get(&format!("/api/portal/quotes/{quote_id}"))
        .token(other_token)
        .await
        .assert_forbidden();
}
