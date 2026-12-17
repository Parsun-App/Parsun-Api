use app::features::platform::auth::role::domain::entity::role::{Role, validate_text};
use uuid::Uuid;

#[test]
fn new_trims_text_and_keeps_codes() {
    let id = Uuid::new_v4();
    let role = Role::new(
        id,
        "  Finance  ",
        Some("  Treasury  "),
        true,
        2,
        None,
        vec!["USERS_VIEW_LIST".to_owned()],
    )
    .expect("role");

    assert_eq!(role.id(), id);
    assert_eq!(role.name(), "Finance");
    assert_eq!(role.description(), Some("Treasury"));
    assert!(role.active());
    assert_eq!(role.version(), 2);
    assert_eq!(role.system_key(), None);
    assert!(!role.system_administrator());
    assert_eq!(role.codes(), &["USERS_VIEW_LIST".to_owned()]);
}

#[test]
fn system_administrator_is_detected_from_system_key() {
    let role = Role::new(
        Uuid::new_v4(),
        "System administrator",
        None,
        true,
        0,
        Some("SYSTEM_ADMIN".to_owned()),
        vec![],
    )
    .expect("role");

    assert!(role.system_administrator());
    assert_eq!(role.system_key(), Some("SYSTEM_ADMIN"));
}

#[test]
fn new_rejects_blank_or_long_name_and_long_description() {
    let id = Uuid::new_v4();
    let long_name = "r".repeat(101);
    let long_description = "d".repeat(501);

    assert!(Role::new(id, "", None, true, 0, None, vec![]).is_err());
    assert!(Role::new(id, "   ", None, true, 0, None, vec![]).is_err());
    assert!(Role::new(id, &long_name, None, true, 0, None, vec![]).is_err());
    assert!(Role::new(id, "Finance", Some(&long_description), true, 0, None, vec![]).is_err());
}

#[test]
fn reconstitute_preserves_values() {
    let id = Uuid::new_v4();
    let role = Role::reconstitute(
        id,
        "Operator".to_owned(),
        Some("Daily".to_owned()),
        true,
        4,
        Some("OPERATOR".to_owned()),
        vec!["SALES_ORDERS_VIEW_LIST".to_owned()],
    );

    assert_eq!(role.id(), id);
    assert_eq!(role.name(), "Operator");
    assert_eq!(role.description(), Some("Daily"));
    assert_eq!(role.version(), 4);
    assert!(!role.system_administrator());
}

#[test]
fn validate_text_enforces_required_and_length() {
    assert_eq!(validate_text(None, 10, false).expect("optional"), None);
    assert!(validate_text(None, 10, true).is_err());
    assert!(validate_text(Some("  "), 10, true).is_err());
    assert_eq!(
        validate_text(Some(" ok "), 10, true).expect("trimmed"),
        Some("ok".to_owned())
    );
    assert!(validate_text(Some(&"x".repeat(11)), 10, false).is_err());
}
