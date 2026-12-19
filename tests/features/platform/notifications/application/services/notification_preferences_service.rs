use app::features::platform::notifications::application::exceptions::NotificationError;
use app::features::platform::notifications::application::services::notification_preferences_service;
use app::features::platform::notifications::infrastructure::persistence::adapters::postgres_notification_preferences_repository::PostgresNotificationPreferencesRepository;
use laravel::testing::prelude::*;

use crate::support::auth::{admin_id, operator_id};

#[laravel::test]
async fn admin_preferences_include_all_mutating_modules_by_default(_app: Application) -> laravel::Result<()> {
    let repository = PostgresNotificationPreferencesRepository::new();

    let view = notification_preferences_service::get(&repository, admin_id())
        .await
        .expect("preferences");

    assert!(view.enabled);
    let modules: Vec<&str> = view.modules.iter().map(|module| module.module.as_str()).collect();
    assert!(modules.contains(&"CATALOG_PRODUCTS"));
    assert!(modules.contains(&"COMPANY"));
    assert!(modules.contains(&"SALES_QUOTES"));
    assert!(!modules.contains(&"AUDIT_TRAIL"));
    assert!(modules.windows(2).all(|pair| pair[0] <= pair[1]));
    assert!(view.modules.iter().all(|module| module.enabled));
    assert!(
        view.modules
            .iter()
            .find(|module| module.module == "COMPANY")
            .is_some_and(|module| module.label_key == "platform.auth.domains.company")
    );
    Ok(())
}

#[laravel::test]
async fn operator_with_seeded_permissions_has_payables_module(_app: Application) -> laravel::Result<()> {
    let repository = PostgresNotificationPreferencesRepository::new();

    let view = notification_preferences_service::get(&repository, operator_id())
        .await
        .expect("preferences");
    assert!(view.enabled);
    let modules: Vec<&str> = view.modules.iter().map(|module| module.module.as_str()).collect();
    assert_eq!(
        modules,
        vec!["FINANCE_TREASURY_PAYABLES", "FINANCE_TREASURY_RECEIVABLES"]
    );

    let error = notification_preferences_service::update(
        &repository,
        operator_id(),
        true,
        vec![("CATALOG_PRODUCTS".to_owned(), false)],
    )
    .await
    .expect_err("ineligible module");
    assert!(matches!(error, NotificationError::Validation(message) if message.contains("not eligible")));
    Ok(())
}

#[laravel::test]
async fn admin_updates_and_persists_preferences(app: Application) -> laravel::Result<()> {
    let repository = PostgresNotificationPreferencesRepository::new();

    let updated = notification_preferences_service::update(
        &repository,
        admin_id(),
        false,
        vec![("CATALOG_PRODUCTS".to_owned(), false)],
    )
    .await
    .expect("updated");

    assert!(!updated.enabled);
    assert!(
        updated
            .modules
            .iter()
            .find(|module| module.module == "CATALOG_PRODUCTS")
            .is_some_and(|module| !module.enabled)
    );
    assert!(
        updated
            .modules
            .iter()
            .find(|module| module.module == "COMPANY")
            .is_some_and(|module| module.enabled)
    );

    app.assert_database_has(
        "notification_preferences",
        json!({ "user_id": admin_id().to_string(), "enabled": false }),
    )
    .await;
    app.assert_database_has(
        "notification_module_preferences",
        json!({
            "user_id": admin_id().to_string(),
            "module": "CATALOG_PRODUCTS",
            "enabled": false
        }),
    )
    .await;

    let reloaded = notification_preferences_service::get(&repository, admin_id())
        .await
        .expect("reloaded");
    assert!(!reloaded.enabled);
    assert!(
        reloaded
            .modules
            .iter()
            .find(|module| module.module == "CATALOG_PRODUCTS")
            .is_some_and(|module| !module.enabled)
    );
    Ok(())
}

#[laravel::test]
async fn rejects_unknown_module_updates(_app: Application) -> laravel::Result<()> {
    let repository = PostgresNotificationPreferencesRepository::new();
    let error = notification_preferences_service::update(
        &repository,
        admin_id(),
        true,
        vec![("NOT_A_MODULE".to_owned(), false)],
    )
    .await
    .expect_err("unknown module");
    assert!(matches!(error, NotificationError::Validation(message) if message.contains("Unknown module")));
    Ok(())
}
