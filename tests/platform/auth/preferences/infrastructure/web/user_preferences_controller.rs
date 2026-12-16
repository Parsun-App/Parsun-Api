use laravel::testing::prelude::*;

use crate::support::auth::{admin_id, admin_token, operator_token};

#[laravel::test]
async fn requires_authentication_for_preferences(app: Application) {
    app.get("/api/auth/preferences").await.assert_unauthorized();
    app.put("/api/auth/preferences")
        .json(json!({}))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn returns_default_preferences_when_none_saved(app: Application) {
    app.get("/api/auth/preferences")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json(json!({
            "themeMode": "system",
            "colorMode": "minimal",
            "shortcutsEnabled": false,
            "showShortcutHints": true,
            "language": "es"
        }));
}

#[laravel::test]
async fn updates_preferences_and_persists_them(app: Application) {
    let response = app
        .put("/api/auth/preferences")
        .token(admin_token())
        .json(json!({
            "themeMode": "dark",
            "colorMode": "informative",
            "shortcutsEnabled": true,
            "showShortcutHints": false,
            "language": "en"
        }))
        .await;

    response.assert_ok().assert_json(json!({
        "themeMode": "dark",
        "colorMode": "informative",
        "shortcutsEnabled": true,
        "showShortcutHints": false,
        "language": "en"
    }));

    app.assert_database_has(
        "auth_user_preferences",
        json!({
            "user_id": admin_id().to_string(),
            "theme_mode": "dark",
            "color_mode": "informative",
            "shortcuts_enabled": true,
            "show_shortcut_hints": false,
            "language": "en"
        }),
    )
    .await;

    app.get("/api/auth/preferences")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("themeMode", "dark")
        .assert_json_path("language", "en");
}

#[laravel::test]
async fn update_preserves_current_language_when_language_omitted(app: Application) {
    app.put("/api/auth/preferences")
        .token(operator_token())
        .json(json!({
            "themeMode": "light",
            "colorMode": "minimal",
            "shortcutsEnabled": false,
            "showShortcutHints": true,
            "language": "en"
        }))
        .await
        .assert_ok();

    app.put("/api/auth/preferences")
        .token(operator_token())
        .json(json!({
            "themeMode": "system",
            "colorMode": "informative",
            "shortcutsEnabled": true,
            "showShortcutHints": false
        }))
        .await
        .assert_ok()
        .assert_json_path("themeMode", "system")
        .assert_json_path("language", "en");
}

#[laravel::test]
async fn update_rejects_missing_or_invalid_fields(app: Application) {
    app.put("/api/auth/preferences")
        .token(admin_token())
        .json(json!({ "themeMode": "dark" }))
        .await
        .assert_bad_request();

    let valid = json!({
        "themeMode": "system",
        "colorMode": "minimal",
        "shortcutsEnabled": false,
        "showShortcutHints": true
    });

    for (field, value) in [("themeMode", json!("neon")), ("colorMode", json!("rainbow"))] {
        let mut body = valid.clone();
        body[field] = value;
        app.put("/api/auth/preferences")
            .token(admin_token())
            .json(body)
            .await
            .assert_bad_request();
    }

    let mut body = valid.clone();
    body["language"] = json!("fr");
    app.put("/api/auth/preferences")
        .token(admin_token())
        .json(body)
        .await
        .assert_bad_request();

    let mut body = valid;
    body["showShortcutHints"] = json!("yes");
    app.put("/api/auth/preferences")
        .token(admin_token())
        .json(body)
        .await
        .assert_ok();
}
