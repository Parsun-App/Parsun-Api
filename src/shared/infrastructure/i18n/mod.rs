pub mod business;
pub mod middleware;
pub mod notification;
pub mod shared_business_messages;
pub mod translator;
pub mod validation;

pub use middleware::SetLocale;
pub use translator::{current_locale, supported_locale, text, text_args, text_for, with_locale};

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct LocalizedMessage(pub String);

const DETAIL_KEYS: &[(&str, &str)] = &[
    ("Unsupported language", "validation.unsupported_language"),
    ("Upload a PNG or JPEG image", "validation.image_upload"),
    ("Only PNG and JPEG images are supported", "validation.image_upload"),
    ("Invalid PNG or JPEG image", "validation.invalid_image"),
    ("Invalid image dimensions", "validation.image_dimensions"),
    ("Cannot read image", "validation.invalid_image"),
    ("Cannot decode image", "validation.invalid_image"),
    ("Invalid logo image", "validation.invalid_image"),
    ("Cannot process logo image", "validation.invalid_image"),
    ("Invalid phone number", "validation.phone"),
    ("Required text is missing", "validation.required_text"),
    ("Password cannot be null or empty", "validation.password_required"),
    ("Email cannot be null or empty", "validation.email_required"),
    ("Email cannot exceed 255 characters", "validation.email_length"),
    ("User name is required", "validation.username_required"),
    ("Role and department are required", "validation.assignments_required"),
    ("Email and password are required", "validation.credentials_required"),
    ("Current password is required", "validation.current_password_required"),
    ("Current password is incorrect", "validation.current_password_incorrect"),
    ("Select active role and department", "access.active_assignments"),
    (
        "At least one active system administrator must remain",
        "access.keep_administrator",
    ),
    ("Protected system role cannot be changed", "access.protected_role"),
    ("Role name already exists", "access.duplicate_role"),
    ("Reassign users before deactivating role", "access.role_reassign"),
    ("Protected or referenced role cannot be deleted", "access.role_delete"),
    ("Department name already exists", "access.duplicate_department"),
    (
        "Reassign users before deactivating department",
        "access.department_reassign",
    ),
    ("Reassign users before deleting department", "access.department_delete"),
    ("Record changed; reload and retry", "access.changed"),
    ("Quantity must be greater than zero", "validation.quantity_positive"),
    ("Unit price must be greater than zero", "validation.price_positive"),
    ("Adjusted quantity cannot be negative", "validation.quantity_negative"),
    ("Product id cannot be null", "validation.product_required"),
    ("Product name cannot be null", "validation.product_name_required"),
    ("Product code cannot be null", "validation.product_code_required"),
    ("Page must be zero or greater", "validation.page"),
    ("Stock quantity must be positive", "validation.quantity_positive"),
    ("Allocation quantity must be positive", "validation.quantity_positive"),
    ("Amount to add must be positive", "validation.quantity_positive"),
    ("Amount to remove must be positive", "validation.quantity_positive"),
    ("Amount to reserve must be positive", "validation.quantity_positive"),
    ("Amount to release must be positive", "validation.quantity_positive"),
    ("Amount to deduct must be positive", "validation.quantity_positive"),
];

fn number_at(source: &str) -> &str {
    let end = source
        .find(|ch: char| !(ch.is_ascii_digit() || ch == '-' || ch == '.'))
        .unwrap_or(source.len());
    &source[..end]
}

fn after_marker<'a>(source: &'a str, marker: &str) -> Option<&'a str> {
    source.split_once(marker).map(|(_, rest)| number_at(rest))
}

fn between_parens(source: &str) -> Option<(&str, &str)> {
    let rest = source.split_once('(')?.1;
    let first = rest.split_once(')')?.0;
    let tail = source.split_once(") excede la cantidad original (")?.1;
    let second = tail.split_once(')')?.0;
    Some((first, second))
}

pub fn translate_detail(source: &str) -> Option<String> {
    if let Some((_, key)) = DETAIL_KEYS.iter().find(|(message, _)| *message == source) {
        return Some(text(key).to_owned());
    }
    if let Some(rest) = source.strip_prefix("Credit note amount cannot exceed the invoice total (") {
        if let Some(amount) = rest.strip_suffix(')') {
            return Some(text_args(
                "validation.credit_note_invoice_total",
                &[amount.to_owned()],
            ));
        }
    }
    if source.starts_with("Invalid email format:") {
        return Some(text("validation.email_format").to_owned());
    }
    if source.contains("requested=") {
        let available = source.split_once("available=").map(|(_, rest)| number_at(rest));
        let reserved = source.split_once("reserved=").map(|(_, rest)| number_at(rest));
        let requested = after_marker(source, "requested=");
        if let Some(requested) = requested {
            if let Some(available) = available.or(reserved) {
                let key = if source.contains("reserved=") {
                    "validation.reserved_quantity"
                } else {
                    "validation.stock_quantity"
                };
                return Some(text_args(key, &[available.to_owned(), requested.to_owned()]));
            }
        }
    }
    if source.starts_with("Invalid text length (maximum ") {
        if let Some(max) = source
            .strip_prefix("Invalid text length (maximum ")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            return Some(text_args("validation.text_length", &[number_at(max).to_owned()]));
        }
    }
    if source.starts_with("Password must be at least ") {
        if let Some(rest) = source.strip_prefix("Password must be at least ") {
            return Some(text_args("validation.password_length", &[number_at(rest).to_owned()]));
        }
    }
    if let Some((first, second)) = between_parens(source) {
        return Some(text_args(
            "validation.return_quantity",
            &[first.to_owned(), second.to_owned()],
        ));
    }
    if (source.starts_with("User name ") || source.starts_with("Password "))
        && (source.contains("must be at least ") || source.contains("cannot exceed "))
        && source.ends_with(" characters")
    {
        let prefix = if source.starts_with("Password ") {
            "validation.password_"
        } else {
            "validation.username_"
        };
        let marker = if source.contains("cannot exceed ") {
            "cannot exceed "
        } else {
            "must be at least "
        };
        let suffix = if marker == "cannot exceed " {
            "maximum"
        } else {
            "minimum"
        };
        if let Some(value) = after_marker(source, marker) {
            return Some(text_args(&format!("{prefix}{suffix}"), &[value.to_owned()]));
        }
    }
    if source.starts_with("Search must not exceed ") {
        if let Some(rest) = source.strip_prefix("Search must not exceed ") {
            return Some(text_args("validation.search_maximum", &[number_at(rest).to_owned()]));
        }
    }
    if source.starts_with("Size must be between ") {
        if let Some(rest) = source.strip_prefix("Size must be between ") {
            if let Some((min, max)) = rest.split_once(" and ") {
                return Some(text_args(
                    "validation.page_size_limits",
                    &[number_at(min).to_owned(), number_at(max).to_owned()],
                ));
            }
        }
    }
    None
}

pub fn http_error(status: u16, source: impl std::fmt::Display) -> laravel::Error {
    let raw = source.to_string();
    let translated = translate_message(&raw);
    laravel::Error::new(status, LocalizedMessage(translated))
}

pub fn translate_message(source: &str) -> String {
    if let Some(translated) = translate_detail(source) {
        return translated;
    }
    if let Some(translated) = translate_business(source) {
        return translated;
    }
    if translator::has_key(source) {
        return text(source).to_owned();
    }
    source.to_owned()
}

pub fn translate_business(source: &str) -> Option<String> {
    business::translate(source).map(|key| text(key).to_owned())
}
