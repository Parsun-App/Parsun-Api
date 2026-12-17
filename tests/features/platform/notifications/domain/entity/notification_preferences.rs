use std::collections::HashMap;

use app::features::platform::notifications::domain::entity::notification_preferences::NotificationPreferences;

#[test]
fn defaults_enable_everything() {
    let preferences = NotificationPreferences::defaults();
    assert!(preferences.enabled);
    assert!(preferences.modules.is_empty());
    assert!(preferences.module_enabled("CATALOG_PRODUCTS"));
    assert!(preferences.module_enabled("COMPANY"));
}

#[test]
fn module_enabled_reads_stored_overrides() {
    let mut preferences = NotificationPreferences::defaults();
    preferences.modules.insert("COMPANY".to_owned(), false);
    assert!(!preferences.module_enabled("COMPANY"));
    assert!(preferences.module_enabled("CATALOG_PRODUCTS"));
}

#[test]
fn with_merges_module_updates_and_replaces_master_flag() {
    let preferences = NotificationPreferences {
        enabled: true,
        modules: HashMap::from([("COMPANY".to_owned(), false)]),
    };
    let updated = preferences.with(false, HashMap::from([("CATALOG_PRODUCTS".to_owned(), false)]));
    assert!(!updated.enabled);
    assert!(!updated.module_enabled("COMPANY"));
    assert!(!updated.module_enabled("CATALOG_PRODUCTS"));
    assert!(updated.module_enabled("USERS"));
    assert!(preferences.enabled);
}
