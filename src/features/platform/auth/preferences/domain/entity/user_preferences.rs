use serde::{Deserialize, Serialize};

use crate::features::platform::auth::preferences::domain::valueobjects::supported_language;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UserPreferences {
    pub theme_mode: String,
    pub color_mode: String,
    pub shortcuts_enabled: bool,
    pub show_shortcut_hints: bool,
    pub language: String,
}

impl UserPreferences {
    pub fn new(
        theme_mode: &str,
        color_mode: &str,
        shortcuts_enabled: bool,
        show_shortcut_hints: bool,
        language: Option<&str>,
    ) -> Result<Self, String> {
        if !matches!(theme_mode, "system" | "light" | "dark") {
            return Err("Unsupported theme mode".into());
        }
        if !matches!(color_mode, "minimal" | "informative") {
            return Err("Unsupported color mode".into());
        }
        Ok(Self {
            theme_mode: theme_mode.to_owned(),
            color_mode: color_mode.to_owned(),
            shortcuts_enabled,
            show_shortcut_hints,
            language: supported_language::require(language)?,
        })
    }

    pub fn defaults() -> Self {
        Self {
            theme_mode: "system".into(),
            color_mode: "minimal".into(),
            shortcuts_enabled: false,
            show_shortcut_hints: true,
            language: "es".into(),
        }
    }

    pub fn with_language(&self, language: &str) -> Result<Self, String> {
        Ok(Self {
            language: supported_language::require_value(language)?,
            ..self.clone()
        })
    }
}
