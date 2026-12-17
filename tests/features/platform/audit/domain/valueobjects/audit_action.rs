use app::features::platform::audit::domain::valueobjects::audit_action;

#[test]
fn parses_known_actions_case_insensitively() {
    assert_eq!(audit_action::parse(" confirm ").expect("confirm"), "CONFIRM");
    assert_eq!(audit_action::parse("pay_all").expect("pay all"), "PAY_ALL");
    assert!(audit_action::AUDIT_ACTIONS.contains(&"CREATE"));
}

#[test]
fn rejects_unknown_actions() {
    let error = audit_action::parse("VIEW_LIST").expect_err("unknown action");
    assert!(error.contains("Unknown audit action"));
}

#[test]
fn builds_translation_label_key() {
    assert_eq!(audit_action::label_key("CONFIRM"), "audit.actions.CONFIRM");
}
