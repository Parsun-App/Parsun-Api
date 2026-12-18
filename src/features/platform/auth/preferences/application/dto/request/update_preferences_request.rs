#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePreferencesRequest {
    pub theme_mode: Option<String>,
    pub color_mode: Option<String>,
    pub shortcuts_enabled: Option<bool>,
    pub show_shortcut_hints: Option<bool>,
    pub language: Option<String>,
}
