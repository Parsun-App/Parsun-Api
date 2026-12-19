use std::collections::{HashMap, HashSet};
use uuid::Uuid;

use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::auth::authorization::domain::services::permission_metadata::{
    domain_label_key, notification_eligible_modules,
};
use crate::features::platform::auth::authorization::domain::services::permission_registry::actions_for;
use crate::features::platform::notifications::application::activity::services::activity_action_policy;
use crate::features::platform::notifications::application::dto::request::notification_queries::UpdatePreferencesRequest;
use crate::features::platform::notifications::application::dto::response::notification_responses::{
    ModulePreferenceResponse, PreferencesResponse,
};
use crate::features::platform::notifications::application::exceptions::NotificationError;
use crate::features::platform::notifications::domain::entity::notification_preferences::NotificationPreferences;
use crate::features::platform::notifications::domain::repository::notification_preferences_repository::NotificationPreferencesRepository;

#[derive(Debug, Clone)]
pub struct ModulePreferenceView {
    pub module: String,
    pub label_key: String,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub struct PreferencesView {
    pub enabled: bool,
    pub modules: Vec<ModulePreferenceView>,
}

async fn eligible_modules(user_id: Uuid) -> Result<Vec<String>, NotificationError> {
    let current = access_service::resolve(user_id).await?;
    if current.system_administrator {
        let mut modules = notification_eligible_modules();
        modules.sort();
        return Ok(modules);
    }
    let mut modules: HashSet<String> = HashSet::new();
    for spec in crate::features::permissions::modules() {
        let prefix = format!("{}_", spec.name);
        if current.permissions.iter().any(|code| {
            code.strip_prefix(&prefix)
                .is_some_and(activity_action_policy::is_mutating)
        }) {
            modules.insert(spec.name.to_owned());
        }
    }
    let mut result: Vec<String> = modules.into_iter().collect();
    result.sort();
    Ok(result)
}

pub async fn get<R: NotificationPreferencesRepository>(
    repository: &R,
    user_id: Uuid,
) -> Result<PreferencesView, NotificationError> {
    let preferences = repository
        .find(user_id)
        .await?
        .unwrap_or_else(NotificationPreferences::defaults);
    let modules = eligible_modules(user_id)
        .await?
        .into_iter()
        .map(|module| ModulePreferenceView {
            label_key: domain_label_key(&module),
            enabled: preferences.module_enabled(&module),
            module,
        })
        .collect();
    Ok(PreferencesView {
        enabled: preferences.enabled,
        modules,
    })
}

pub async fn update<R: NotificationPreferencesRepository>(
    repository: &R,
    user_id: Uuid,
    enabled: bool,
    requested_modules: Vec<(String, bool)>,
) -> Result<PreferencesView, NotificationError> {
    let eligible = eligible_modules(user_id).await?;
    for (module, _) in &requested_modules {
        if actions_for(module).is_none() {
            return Err(NotificationError::Validation(format!("Unknown module: {module}")));
        }
        if !eligible.contains(module) {
            return Err(NotificationError::Validation(format!(
                "Module is not eligible for notifications: {module}"
            )));
        }
    }
    let existing = repository
        .find(user_id)
        .await?
        .unwrap_or_else(NotificationPreferences::defaults);
    let modules: HashMap<String, bool> = requested_modules.into_iter().collect();
    repository.save(user_id, &existing.with(enabled, modules)).await?;
    get(repository, user_id).await
}

fn to_response(view: PreferencesView) -> PreferencesResponse {
    PreferencesResponse {
        enabled: view.enabled,
        modules: view
            .modules
            .into_iter()
            .map(|module| ModulePreferenceResponse {
                module: module.module,
                label_key: module.label_key,
                enabled: module.enabled,
            })
            .collect(),
    }
}

pub async fn get_response<R: NotificationPreferencesRepository>(
    repository: &R,
    user_id: Uuid,
) -> Result<PreferencesResponse, NotificationError> {
    Ok(to_response(get(repository, user_id).await?))
}

pub async fn update_from_request<R: NotificationPreferencesRepository>(
    repository: &R,
    user_id: Uuid,
    request: UpdatePreferencesRequest,
) -> Result<PreferencesResponse, NotificationError> {
    let mut modules = Vec::new();
    if let Some(requested) = request.modules {
        for item in requested {
            let module = item
                .module
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
                .ok_or_else(|| NotificationError::Validation("Module is required".into()))?;
            modules.push((module, item.enabled));
        }
    }
    Ok(to_response(
        update(repository, user_id, request.enabled, modules).await?,
    ))
}
