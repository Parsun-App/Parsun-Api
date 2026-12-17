use app::features::platform::auth::authorization::domain::services::permission_metadata::{
    catalog_areas, domain_label_key, module_key, notification_eligible_modules,
};

#[test]
fn derives_module_keys_and_label_keys() {
    assert_eq!(module_key("USERS"), "users");
    assert_eq!(module_key("CONTACTS_CUSTOMERS"), "customers");
    assert_eq!(module_key("CONTACTS_SUPPLIERS"), "suppliers");
    assert_eq!(domain_label_key("SALES_ORDERS"), "platform.auth.domains.sales_orders");
}

#[test]
fn builds_sorted_catalog_areas_with_permissions() {
    let areas = catalog_areas();

    assert_eq!(areas.first().expect("first area").area, "SALES");
    assert_eq!(areas.last().expect("last area").area, "PLATFORM");
    assert!(areas.windows(2).all(|pair| pair[0].sort_order <= pair[1].sort_order));

    let platform = areas.iter().find(|area| area.area == "PLATFORM").expect("platform");
    let platform_sub = platform.submodules.first().expect("platform submodule");
    let users = platform_sub
        .domains
        .iter()
        .find(|domain| domain.module == "USERS")
        .expect("users domain");
    assert_eq!(users.label_key, "platform.auth.domains.users");
    assert!(
        users
            .permissions
            .iter()
            .any(|permission| permission.code == "USERS_CREATE")
    );
    assert!(
        users
            .permissions
            .windows(2)
            .all(|pair| pair[0].sort_order <= pair[1].sort_order)
    );
}

#[test]
fn notification_eligible_modules_exclude_read_only_modules() {
    let modules = notification_eligible_modules();

    assert!(modules.contains(&"USERS".to_owned()));
    assert!(!modules.contains(&"AUDIT_TRAIL".to_owned()));
    assert!(!modules.contains(&"DASHBOARD".to_owned()));
}
