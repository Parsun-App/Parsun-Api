use super::permission_registry::{actions_for, module_actions};
use crate::features::permissions::module;

pub fn module_key(module_name: &str) -> String {
    module(module_name)
        .map(|spec| spec.key.to_owned())
        .unwrap_or_else(|| module_name.to_ascii_lowercase())
}

pub fn domain_label_key(module_name: &str) -> String {
    format!("platform.auth.domains.{}", module_key(module_name))
}

pub fn notification_eligible_modules() -> Vec<String> {
    let mut result = Vec::new();
    for (module, actions) in module_actions() {
        if actions
            .iter()
            .any(|action| crate::features::platform::notifications::application::activity::services::activity_action_policy::is_mutating(action))
        {
            result.push(module.to_owned());
        }
    }
    result.sort();
    result
}
