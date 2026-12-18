use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Unsupported color mode",
            "platform.auth.preferences.errors.unsupportedColorMode",
        ),
        (
            "Unsupported language",
            "platform.auth.preferences.errors.unsupportedLanguage",
        ),
        (
            "Unsupported theme mode",
            "platform.auth.preferences.errors.unsupportedThemeMode",
        ),
    ],
    prefixes: &[],
};

pub fn register_messages() {
    register(&MESSAGES);
}
