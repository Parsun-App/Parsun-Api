use std::collections::{HashMap, HashSet};

use crate::features::permissions::{all_permissions, module, modules};

pub fn module_actions() -> Vec<(&'static str, &'static [&'static str])> {
    modules()
        .into_iter()
        .map(|module| (module.name, module.actions))
        .collect()
}

pub fn actions_for(module_name: &str) -> Option<&'static [&'static str]> {
    module(module_name).map(|module| module.actions)
}

pub fn modules_map() -> HashMap<&'static str, &'static [&'static str]> {
    module_actions().into_iter().collect()
}

pub fn parse_code(code: &str) -> Option<(&'static str, &'static str)> {
    for module in modules() {
        if let Some(action) = code.strip_prefix(module.name).and_then(|rest| rest.strip_prefix('_')) {
            if let Some(found) = module.actions.iter().find(|candidate| **candidate == action) {
                return Some((module.name, found));
            }
        }
    }
    None
}

pub fn is_valid_code(code: &str) -> bool {
    parse_code(code).is_some()
}

pub fn is_valid_permission(module_name: &str, action: &str) -> bool {
    actions_for(module_name).is_some_and(|actions| actions.contains(&action))
}

pub fn require_module_roots(codes: &[String]) -> Result<(), String> {
    let mut grouped: HashMap<&str, HashSet<&str>> = HashMap::new();
    for code in codes {
        let Some((module, action)) = parse_code(code) else {
            return Err(format!("Unsupported permission: {code}"));
        };
        grouped.entry(module).or_default().insert(action);
    }
    for (module, actions) in grouped {
        let Some(valid) = actions_for(module) else {
            return Err(format!("Unsupported permission module: {module}"));
        };
        if valid.contains(&"VIEW_LIST") && !actions.contains("VIEW_LIST") {
            let child = actions.iter().min().copied().unwrap_or("");
            return Err(format!(
                "{module}_{child} requires {module}_VIEW_LIST"
            ));
        }
    }
    Ok(())
}

pub fn codes_for_modules() -> Vec<String> {
    all_permissions()
}
