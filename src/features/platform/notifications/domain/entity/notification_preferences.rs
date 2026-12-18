use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct NotificationPreferences {
    pub enabled: bool,
    pub modules: HashMap<String, bool>,
}

impl NotificationPreferences {
    pub fn defaults() -> Self {
        Self {
            enabled: true,
            modules: HashMap::new(),
        }
    }

    pub fn module_enabled(&self, module: &str) -> bool {
        self.modules.get(module).copied().unwrap_or(true)
    }

    pub fn with(&self, master_enabled: bool, updated: HashMap<String, bool>) -> Self {
        let mut modules = self.modules.clone();
        modules.extend(updated);
        Self {
            enabled: master_enabled,
            modules,
        }
    }
}
