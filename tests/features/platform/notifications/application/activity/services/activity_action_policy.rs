use app::features::platform::notifications::application::activity::services::activity_action_policy;

#[test]
fn classifies_mutating_actions() {
    for action in [
        "CREATE",
        "EDIT",
        "DELETE",
        "CONFIRM",
        "CANCEL",
        "PAY_ALL",
        "TOGGLE_ACTIVE",
    ] {
        assert!(activity_action_policy::is_mutating(action), "{action} should mutate");
    }
}

#[test]
fn classifies_read_only_and_unknown_actions_as_non_mutating() {
    for action in ["VIEW_LIST", "VIEW_DETAIL", "VIEW", "REPORT_PDF", "UNKNOWN", ""] {
        assert!(
            !activity_action_policy::is_mutating(action),
            "{action} should not mutate"
        );
    }
}
