use app::features::platform::auth::authorization::domain::services::permission_metadata::{
    domain_label_key, module_key, notification_eligible_modules,
};

#[test]
fn derives_module_keys_and_label_keys() {
    assert_eq!(module_key("USERS"), "users");
    assert_eq!(module_key("CONTACTS_CUSTOMERS"), "customers");
    assert_eq!(module_key("CONTACTS_SUPPLIERS"), "suppliers");
    assert_eq!(domain_label_key("SALES_ORDERS"), "platform.auth.domains.sales_orders");
}

#[test]
fn notification_eligible_modules_exclude_read_only_modules() {
    let modules = notification_eligible_modules();

    assert!(modules.contains(&"USERS".to_owned()));
    assert!(!modules.contains(&"AUDIT_TRAIL".to_owned()));
    assert!(!modules.contains(&"DASHBOARD".to_owned()));
}
