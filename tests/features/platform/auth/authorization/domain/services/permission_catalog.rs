use std::collections::HashSet;

use app::features::platform::auth::authorization::domain::services::permission_catalog::{ALL_PERMISSIONS, all_permissions};

#[test]
fn catalog_exposes_all_permissions_without_duplicates() {
    let permissions = all_permissions();
    let unique: HashSet<&str> = permissions.iter().map(String::as_str).collect();

    assert_eq!(permissions.len(), ALL_PERMISSIONS.len());
    assert_eq!(unique.len(), ALL_PERMISSIONS.len());
    assert!(!permissions.is_empty());
}

#[test]
fn catalog_contains_known_permissions() {
    let permissions = all_permissions();

    for expected in [
        "USERS_VIEW_LIST",
        "USERS_CREATE",
        "ROLES_EDIT",
        "DEPARTMENTS_DELETE",
        "CATALOG_CATEGORIES_VIEW_LIST",
        "SYSTEM_TOGGLE_ACTIVE",
    ] {
        assert!(permissions.iter().any(|code| code == expected), "missing {expected}");
    }
}
