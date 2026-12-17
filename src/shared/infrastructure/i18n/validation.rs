use laravel::errors::Errors;
use laravel::http::{IntoResponse, Json, Request, StatusCode};
use laravel::validation::InvalidInput;
use serde_json::{Map, Value, json};

use super::translator::{current_locale, has_key_for, text_args_for, text_for};
use super::translate_message;

fn to_camel(value: &str) -> String {
    let mut result = String::new();
    let mut uppercase = false;
    for ch in value.chars() {
        if ch == '_' || ch == '-' {
            uppercase = true;
        } else if uppercase {
            result.extend(ch.to_uppercase());
            uppercase = false;
        } else {
            result.push(ch);
        }
    }
    result
}

fn to_snake(value: &str) -> String {
    let mut result = String::new();
    for ch in value.chars() {
        if ch.is_uppercase() {
            result.push('_');
            result.extend(ch.to_lowercase());
        } else {
            result.push(ch);
        }
    }
    result
}

fn field_segment(field: &str) -> &str {
    field
        .split('.')
        .filter(|segment| segment.parse::<usize>().is_err())
        .next_back()
        .unwrap_or(field)
}

fn field_label(field: &str) -> String {
    let locale = current_locale();
    let segment = field_segment(field);
    for candidate in [segment.to_owned(), to_camel(segment), to_snake(segment)] {
        let key = format!("validation.fields.{candidate}");
        if has_key_for(&locale, &key) {
            return text_for(&locale, &key);
        }
    }
    segment.to_owned()
}

fn localized(key: &str, args: &[String]) -> String {
    text_args_for(&current_locale(), key, args)
}

fn translate_field_message(field: &str, message: &str) -> String {
    let label = field_label(field);
    if message.ends_with(" field is required.") {
        return localized("validation.constraint.required", &[label]);
    }
    if message.ends_with(" field must be a valid email address.") {
        return localized("validation.constraint.email", &[label]);
    }
    if message == "The password is incorrect." {
        return localized("validation.current_password_incorrect", &[]);
    }
    if let Some(index) = message.find(" field must be at least ") {
        if let Some(value) = message[index + " field must be at least ".len()..]
            .strip_suffix(" characters.")
        {
            return localized("validation.constraint.minimum", &[label, value.to_owned()]);
        }
    }
    if let Some(index) = message.find(" field must not be greater than ") {
        if let Some(value) = message[index + " field must not be greater than ".len()..]
            .strip_suffix(" characters.")
        {
            return localized("validation.constraint.maximum", &[label, value.to_owned()]);
        }
    }
    if let Some(index) = message.find(" field must be between ") {
        if let Some(rest) = message[index + " field must be between ".len()..].strip_suffix(" characters.") {
            if let Some((min, max)) = rest.split_once(" and ") {
                return localized(
                    "validation.constraint.size",
                    &[label, min.to_owned(), max.to_owned()],
                );
            }
        }
    }
    let translated = translate_message(message);
    if translated != message {
        return translated;
    }
    localized("errors.invalid_field", &[label])
}

fn translated_errors(invalid: &InvalidInput) -> Map<String, Value> {
    let mut result = Map::new();
    for (field, messages) in invalid.errors() {
        let translated: Vec<Value> = messages
            .iter()
            .map(|message| Value::from(translate_field_message(field, message)))
            .collect();
        result.insert(field.clone(), Value::Array(translated));
    }
    result
}

pub fn configure(errors: &mut Errors) {
    errors.render::<InvalidInput, _>(|invalid: &InvalidInput, _request: &Request, status: StatusCode| {
        let errors = translated_errors(invalid);
        let message = errors
            .values()
            .filter_map(|value| value.as_array())
            .flat_map(|messages| messages.iter())
            .find_map(|value| value.as_str())
            .map(str::to_owned)
            .unwrap_or_else(|| localized("errors.invalid_request", &[]));
        let body = json!({ "message": message, "errors": Value::Object(errors) });
        Some((status, Json(body)).into_response())
    });
}
