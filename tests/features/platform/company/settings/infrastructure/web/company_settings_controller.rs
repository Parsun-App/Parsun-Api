use laravel::testing::prelude::*;

use crate::support::auth::{admin_token, operator_token};

#[laravel::test]
async fn requires_authentication_and_permission(app: Application) {
    app.get("/api/company/settings").await.assert_unauthorized();
    app.put("/api/company/settings")
        .json(json!({ "unitsEnabled": false, "sellByLotEnabled": false }))
        .await
        .assert_unauthorized();

    app.get("/api/company/settings")
        .token(operator_token())
        .await
        .assert_forbidden();
    app.put("/api/company/settings")
        .token(operator_token())
        .json(json!({ "unitsEnabled": false, "sellByLotEnabled": false }))
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn admin_reads_default_settings(app: Application) {
    app.get("/api/company/settings")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({
            "unitsEnabled": true,
            "sellByLotEnabled": true
        }));
}

#[laravel::test]
async fn admin_updates_settings_and_persists_them(app: Application) {
    app.put("/api/company/settings")
        .token(admin_token())
        .json(json!({ "unitsEnabled": false, "sellByLotEnabled": true }))
        .await
        .assert_ok()
        .assert_json(json!({
            "unitsEnabled": false,
            "sellByLotEnabled": true
        }));

    app.assert_database_has(
        "company_settings",
        json!({
            "company_id": "92000000-0000-0000-0000-000000000001",
            "units_enabled": false,
            "sell_by_lot_enabled": true
        }),
    )
    .await;

    app.get("/api/company/settings")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({
            "unitsEnabled": false,
            "sellByLotEnabled": true
        }));
}

#[laravel::test]
async fn rejects_missing_settings_flags(app: Application) {
    app.put("/api/company/settings")
        .token(admin_token())
        .json(json!({ "unitsEnabled": false }))
        .await
        .assert_bad_request();

    app.put("/api/company/settings")
        .token(admin_token())
        .json(json!({ "sellByLotEnabled": true }))
        .await
        .assert_bad_request();
}
