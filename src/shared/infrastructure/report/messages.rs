pub fn text(key: &str) -> &'static str {
    crate::shared::infrastructure::i18n::text(key)
}

pub fn code(value: &str) -> String {
    if value.trim().is_empty() {
        return String::new();
    }
    let key = format!(
        "shared.reports.codes.{}",
        value.trim().replace(' ', "_").to_uppercase()
    );
    let translated = crate::shared::infrastructure::i18n::text(&key);
    if translated == key {
        value.to_owned()
    } else {
        translated.to_owned()
    }
}

pub fn today_dd_mm_yyyy() -> String {
    let today = laravel::time::today().to_string();
    date_dd_mm_yyyy(&today)
}

fn is_english() -> bool {
    crate::shared::infrastructure::i18n::current_locale() == "en"
}

pub fn date_dd_mm_yyyy(value: &str) -> String {
    let raw = value.trim();
    if raw.len() >= 10 && raw.as_bytes().get(4) == Some(&b'-') {
        if is_english() {
            format!("{}/{}/{}", &raw[5..7], &raw[8..10], &raw[0..4])
        } else {
            format!("{}/{}/{}", &raw[8..10], &raw[5..7], &raw[0..4])
        }
    } else {
        raw.to_owned()
    }
}

pub fn datetime_dd_mm_yyyy(value: &str) -> String {
    let raw = value.trim().replace('T', " ");
    if raw.len() >= 16 && raw.as_bytes().get(4) == Some(&b'-') {
        if is_english() {
            format!("{}/{}/{} {}", &raw[5..7], &raw[8..10], &raw[0..4], &raw[11..16])
        } else {
            format!("{}/{}/{} {}", &raw[8..10], &raw[5..7], &raw[0..4], &raw[11..16])
        }
    } else {
        date_dd_mm_yyyy(raw.trim())
    }
}

fn group_thousands(digits: &str) -> String {
    let separator = if is_english() { ',' } else { '.' };
    let negative = digits.starts_with('-');
    let clean = digits.trim_start_matches('-');
    let mut grouped = String::new();
    for (index, ch) in clean.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.insert(0, separator);
        }
        grouped.insert(0, ch);
    }
    if negative { format!("-{grouped}") } else { grouped }
}

pub fn decimal_es(value: f64, decimals: usize) -> String {
    let fixed = format!("{:.*}", decimals, value);
    let negative = fixed.starts_with('-');
    let clean = fixed.trim_start_matches('-');
    let (int_part, frac_part) = clean.split_once('.').unwrap_or((clean, ""));
    let grouped = group_thousands(int_part);
    let decimal_separator = if is_english() { '.' } else { ',' };
    let body = if decimals > 0 {
        format!("{grouped}{decimal_separator}{frac_part}")
    } else {
        grouped
    };
    if negative { format!("-{body}") } else { body }
}

pub fn decimal_es_str(value: &str, decimals: usize) -> String {
    decimal_es(value.trim().parse::<f64>().unwrap_or(0.0), decimals)
}

pub fn money(value: &str) -> String {
    format!("${}", decimal_es_str(value, 2))
}

pub fn number(value: &str) -> String {
    decimal_es_str(value, 2)
}

pub fn file_name(key: &str, suffix: Option<&str>, extension: &str) -> String {
    let stem = crate::shared::infrastructure::i18n::text(key);
    match suffix {
        Some(value) if !value.trim().is_empty() => format!("{stem}-{}.{extension}", value.trim()),
        _ => format!("{stem}.{extension}"),
    }
}

pub fn format_counts(pattern: &str, counts: &[i64]) -> String {
    let mut result = pattern.to_owned();
    for count in counts {
        if let Some(index) = result.find("%d") {
            result.replace_range(index..index + 2, &count.to_string());
        }
    }
    result
}
