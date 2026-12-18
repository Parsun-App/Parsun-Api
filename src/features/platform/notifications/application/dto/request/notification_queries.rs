#[laravel::query]
pub struct NotificationListQuery {
    pub unread: Option<bool>,
}

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
pub struct ModulePreferenceRequest {
    pub module: Option<String>,
    #[serde(default)]
    pub enabled: bool,
}

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
pub struct UpdatePreferencesRequest {
    #[serde(default)]
    pub enabled: bool,
    pub modules: Option<Vec<ModulePreferenceRequest>>,
}
