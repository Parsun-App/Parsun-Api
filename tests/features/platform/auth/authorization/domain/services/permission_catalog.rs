use std::collections::HashSet;

use app::features::platform::auth::authorization::domain::services::permission_catalog::all_permissions;
use app::features::platform::auth::authorization::domain::services::permission_registry::codes_for_modules;

#[test]
fn catalog_exposes_all_permissions_without_duplicates() {
    let permissions = all_permissions();
    let unique: HashSet<&str> = permissions.iter().map(String::as_str).collect();

    assert_eq!(permissions.len(), codes_for_modules().len());
    assert_eq!(unique.len(), permissions.len());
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
        "PURCHASES_RETURNS_VIEW_LIST",
        "PURCHASES_RETURNS_CREATE",
        "PURCHASES_RETURNS_DELETE",
    ] {
        assert!(permissions.iter().any(|code| code == expected), "missing {expected}");
    }
}
