use std::collections::HashMap;

use app::features::platform::notifications::domain::entity::notification_preferences::NotificationPreferences;
use app::features::platform::notifications::domain::repository::notification_preferences_repository::NotificationPreferencesRepository;
use app::features::platform::notifications::infrastructure::persistence::adapters::postgres_notification_preferences_repository::PostgresNotificationPreferencesRepository;
use laravel::testing::prelude::*;

use crate::support::auth::admin_id;

#[laravel::test]
async fn returns_none_until_preferences_are_saved(_app: Application) -> laravel::Result<()> {
    let repository = PostgresNotificationPreferencesRepository::new();
    assert!(repository.find(admin_id()).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn saves_updates_and_reloads_preferences(app: Application) -> laravel::Result<()> {
    let repository = PostgresNotificationPreferencesRepository::new();
    let preferences = NotificationPreferences {
        enabled: false,
        modules: HashMap::from([("CATALOG_PRODUCTS".to_owned(), false)]),
    };
    repository.save(admin_id(), &preferences).await?;

    let loaded = repository.find(admin_id()).await?.expect("preferences");
    assert!(!loaded.enabled);
    assert!(!loaded.module_enabled("CATALOG_PRODUCTS"));
    assert!(loaded.module_enabled("COMPANY"));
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

    let updated = NotificationPreferences {
        enabled: true,
        modules: HashMap::from([("CATALOG_PRODUCTS".to_owned(), true), ("COMPANY".to_owned(), false)]),
    };
    repository.save(admin_id(), &updated).await?;
    let reloaded = repository.find(admin_id()).await?.expect("reloaded");
    assert!(reloaded.enabled);
    assert!(reloaded.module_enabled("CATALOG_PRODUCTS"));
    assert!(!reloaded.module_enabled("COMPANY"));
    app.assert_database_count("notification_preferences", 1).await;
    app.assert_database_count("notification_module_preferences", 2).await;
    Ok(())
}
