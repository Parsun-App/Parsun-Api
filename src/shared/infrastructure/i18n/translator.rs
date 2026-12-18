use std::collections::HashMap;
use std::sync::OnceLock;

include!(concat!(env!("OUT_DIR"), "/translations.rs"));

tokio::task_local! {
    static CURRENT_LOCALE: String;
}

fn map() -> &'static HashMap<(&'static str, &'static str), &'static str> {
    static MAP: OnceLock<HashMap<(&'static str, &'static str), &'static str>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut map = HashMap::with_capacity(TRANSLATIONS.len());
        for (locale, key, value) in TRANSLATIONS {
            map.insert((*locale, *key), *value);
        }
        map
    })
}

pub fn supported_locale(header: Option<&str>) -> String {
    let Some(header) = header else {
        return "es".to_owned();
    };
    if header.trim().is_empty() {
        return "es".to_owned();
    }
    let mut selected: Option<(&str, f32)> = None;
    for part in header.split(',') {
        let mut pieces = part.split(';');
        let tag = pieces.next().unwrap_or_default().trim();
        let mut weight = 1.0_f32;
        for piece in pieces {
            let piece = piece.trim();
            if let Some(raw) = piece.strip_prefix("q=") {
                weight = raw.parse::<f32>().unwrap_or(0.0);
            }
        }
        if weight <= 0.0 {
            continue;
        }
        let language = tag.split('-').next().unwrap_or_default().to_ascii_lowercase();
        let language = match language.as_str() {
            "en" => "en",
            "es" => "es",
            _ => continue,
        };
        if selected.is_none_or(|(_, current)| weight > current) {
            selected = Some((language, weight));
        }
    }
    selected
        .map(|(language, _)| language.to_owned())
        .unwrap_or_else(|| "es".to_owned())
}

pub fn current_locale() -> String {
    CURRENT_LOCALE
        .try_with(Clone::clone)
        .unwrap_or_else(|_| "es".to_owned())
}

pub async fn with_locale<F, T>(locale: String, future: F) -> T
where
    F: std::future::Future<Output = T>,
{
    CURRENT_LOCALE.scope(locale, future).await
}

pub fn has_key(key: &str) -> bool {
    has_key_for(&current_locale(), key)
}

pub fn has_key_for(locale: &str, key: &str) -> bool {
    let locale = locale_key(locale);
    TRANSLATIONS
        .iter()
        .any(|(entry_locale, entry_key, _)| *entry_locale == locale && *entry_key == key)
}

fn locale_key(locale: &str) -> &'static str {
    if locale == "en" { "en" } else { "es" }
}

fn lookup(locale: &str, key: &str) -> Option<&'static str> {
    map().get(&(locale_key(locale), key)).copied()
}

pub fn text(key: &str) -> &'static str {
    let locale = current_locale();
    if let Some(value) = lookup(&locale, key) {
        return value;
    }
    if let Some(value) = lookup("es", key) {
        return value;
    }
    Box::leak(key.to_owned().into_boxed_str())
}

pub fn text_for(locale: &str, key: &str) -> String {
    if let Some(value) = lookup(locale, key) {
        return value.to_owned();
    }
    if let Some(value) = lookup("es", key) {
        return value.to_owned();
    }
    key.to_owned()
}

pub fn text_args(key: &str, args: &[String]) -> String {
    text_args_for(&current_locale(), key, args)
}

pub fn text_args_for(locale: &str, key: &str, args: &[String]) -> String {
    let mut value = text_for(locale, key);
    for (index, arg) in args.iter().enumerate() {
        value = value.replace(&format!("{{{index}}}"), arg);
    }
    value
}
