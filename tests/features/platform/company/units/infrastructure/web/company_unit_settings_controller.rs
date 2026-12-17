use laravel::testing::prelude::*;

use crate::support::auth::{admin_token, operator_token};

#[laravel::test]
async fn requires_authentication_and_permission(app: Application) {
    app.get("/api/company/units").await.assert_unauthorized();
    app.get("/api/company/units/presets").await.assert_unauthorized();
    app.put("/api/company/units")
        .json(json!({ "preset": "RETAIL", "units": ["UNIT"] }))
        .await
        .assert_unauthorized();

    app.get("/api/company/units")
        .token(operator_token())
        .await
        .assert_forbidden();
    app.get("/api/company/units/presets")
        .token(operator_token())
        .await
        .assert_forbidden();
    app.put("/api/company/units")
        .token(operator_token())
        .json(json!({ "preset": "RETAIL", "units": ["UNIT"] }))
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn admin_gets_default_units_and_presets(app: Application) {
    app.get("/api/company/units")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("preset", "RETAIL")
        .assert_json_path("enabledUnits", json!(["UNIT", "CM", "M", "M2", "ML", "L", "G", "KG"]));

    app.get("/api/company/units/presets")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_count(10);
}

#[laravel::test]
async fn admin_updates_units_and_persists_them(app: Application) {
    app.put("/api/company/units")
        .token(admin_token())
        .json(json!({ "preset": "CONSTRUCTION", "units": ["M2", "KG"] }))
        .await
        .assert_ok()
        .assert_json(json!({
            "preset": "CONSTRUCTION",
            "enabledUnits": ["UNIT", "M2", "KG"]
        }));

    app.assert_database_has(
        "company_unit_settings",
        json!({ "preset": "CONSTRUCTION", "unit_code": "M2", "enabled": true }),
    )
    .await;
    app.assert_database_count("company_unit_settings", 3).await;

    app.get("/api/company/units")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({
            "preset": "CONSTRUCTION",
            "enabledUnits": ["UNIT", "M2", "KG"]
        }));
}

#[laravel::test]
async fn rejects_invalid_unit_updates(app: Application) {
    app.put("/api/company/units")
        .token(admin_token())
        .json(json!({ "preset": "UNKNOWN", "units": ["UNIT"] }))
        .await
        .assert_bad_request();

    app.put("/api/company/units")
        .token(admin_token())
        .json(json!({ "preset": "RETAIL", "units": ["PARSEC"] }))
        .await
        .assert_bad_request();

    app.put("/api/company/units")
        .token(admin_token())
        .json(json!({ "units": ["UNIT"] }))
        .await
        .assert_bad_request();
}
