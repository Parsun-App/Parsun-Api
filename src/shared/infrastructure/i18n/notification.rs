use super::translator::{current_locale, has_key_for, text_args_for, text_for};

const I18N_PREFIX: &str = "i18n:";

fn resolve_argument(argument: &str, locale: &str) -> String {
    if let Some(key) = argument.strip_prefix(I18N_PREFIX) {
        if has_key_for(locale, key) {
            return text_for(locale, key);
        }
        return argument.to_owned();
    }
    argument.to_owned()
}

pub fn translate_notification(
    title: &str,
    message: &str,
    title_key: Option<&str>,
    message_key: Option<&str>,
    arguments: &[String],
) -> (String, String) {
    translate_notification_for(
        &current_locale(),
        title,
        message,
        title_key,
        message_key,
        arguments,
    )
}

pub fn translate_notification_for(
    locale: &str,
    title: &str,
    message: &str,
    title_key: Option<&str>,
    message_key: Option<&str>,
    arguments: &[String],
) -> (String, String) {
    let resolved: Vec<String> = arguments
        .iter()
        .map(|argument| resolve_argument(argument, locale))
        .collect();
    let title = title_key
        .filter(|key| has_key_for(locale, key))
        .map(|key| text_args_for(locale, key, &resolved))
        .unwrap_or_else(|| title.to_owned());
    let message = message_key
        .filter(|key| has_key_for(locale, key))
        .map(|key| text_args_for(locale, key, &resolved))
        .unwrap_or_else(|| message.to_owned());
    (title, message)
}
