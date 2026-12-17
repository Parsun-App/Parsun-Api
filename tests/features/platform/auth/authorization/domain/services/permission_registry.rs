use app::features::platform::auth::authorization::domain::services::permission_registry::{
    actions_for, codes_for_modules, is_valid_code, is_valid_permission, module_actions, modules_map,
    require_module_roots,
};

#[test]
fn resolves_module_actions_and_single_word_permission_codes() {
    assert!(actions_for("USERS").expect("module").contains(&"CREATE"));
    assert!(actions_for("UNKNOWN").is_none());
    assert!(is_valid_permission("USERS", "VIEW_LIST"));
    assert!(!is_valid_permission("USERS", "TELEPORT"));
    assert!(is_valid_code("COMPANY_VIEW"));
    assert!(is_valid_code("DASHBOARD_VIEW"));
    assert!(is_valid_code("SALES_QUOTES_CREATE"));
    assert!(!is_valid_code("USERS"));
    assert!(!is_valid_code("UNKNOWN_VIEW"));
}

#[test]
fn current_registry_rejects_multi_word_action_codes() {
    // Production currently splits permission codes at the last underscore, so
    // multi-word actions such as VIEW_LIST are reported as unsupported.
    assert!(!is_valid_code("USERS_VIEW_LIST"));
    assert!(!is_valid_code("SALES_QUOTES_VIEW_LIST"));
}

#[test]
fn exposes_modules_and_flattened_codes() {
    let modules = modules_map();
    assert!(modules.contains_key("USERS"));
    assert_eq!(module_actions().len(), modules.len());
    let codes = codes_for_modules();
    assert!(codes.iter().any(|code| code == "USERS_CREATE"));
    assert_eq!(
        codes.len(),
        module_actions().iter().map(|(_, actions)| actions.len()).sum::<usize>()
    );
}

#[test]
fn require_module_roots_accepts_single_word_actions_and_enforces_view_list_root() {
    require_module_roots(&["COMPANY_VIEW".to_owned()]).expect("single word action");

    let error = require_module_roots(&["SALES_QUOTES_CREATE".to_owned()]).expect_err("missing root");
    assert!(error.contains("requires SALES_QUOTES_VIEW_LIST"));
}

#[test]
fn require_module_roots_rejects_unsupported_permissions() {
    let error = require_module_roots(&["SALES_QUOTES_TELEPORT".to_owned()]).expect_err("unknown action");
    assert!(error.contains("Unsupported permission"));

    let error = require_module_roots(&["NO_DELIMITER".to_owned()]).expect_err("unknown module");
    assert!(error.contains("Unsupported permission"));
}
