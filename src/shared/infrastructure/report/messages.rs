use std::collections::HashMap;
use std::sync::OnceLock;

static MESSAGES: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();

fn map() -> &'static HashMap<&'static str, &'static str> {
    MESSAGES.get_or_init(|| {
        let mut map = HashMap::new();
        for line in include_str!("messages_es.properties").lines() {
            let raw = line.trim_end_matches('\r');
            if raw.trim().is_empty() || raw.trim_start().starts_with('#') {
                continue;
            }
            if let Some((key, value)) = raw.split_once('=') {
                let value = value.replace("\\ ", " ");
                map.insert(key.trim(), Box::leak(value.into_boxed_str()) as &'static str);
            }
        }
        map
    })
}

pub fn text(key: &str) -> &'static str {
    map().get(key).copied().unwrap_or_else(|| Box::leak(key.to_owned().into_boxed_str()))
}

pub fn code(value: &str) -> String {
    if value.trim().is_empty() {
        return String::new();
    }
    let key = format!(
        "shared.reports.codes.{}",
        value.trim().replace(' ', "_").to_uppercase()
    );
    map().get(key.as_str()).copied().map(str::to_owned).unwrap_or_else(|| value.to_owned())
}

pub fn today_dd_mm_yyyy() -> String {
    let today = laravel::time::today().to_string();
    date_dd_mm_yyyy(&today)
}

pub fn date_dd_mm_yyyy(value: &str) -> String {
    let raw = value.trim();
    if raw.len() >= 10 && raw.as_bytes().get(4) == Some(&b'-') {
        format!("{}/{}/{}", &raw[8..10], &raw[5..7], &raw[0..4])
    } else {
        raw.to_owned()
    }
}

pub fn datetime_dd_mm_yyyy(value: &str) -> String {
    let raw = value.trim().replace('T', " ");
    if raw.len() >= 16 && raw.as_bytes().get(4) == Some(&b'-') {
        format!("{}/{}/{} {}", &raw[8..10], &raw[5..7], &raw[0..4], &raw[11..16])
    } else {
        date_dd_mm_yyyy(raw.trim())
    }
}

fn group_thousands(digits: &str) -> String {
    let negative = digits.starts_with('-');
    let clean = digits.trim_start_matches('-');
    let mut grouped = String::new();
    for (index, ch) in clean.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.insert(0, '.');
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
    let body = if decimals > 0 { format!("{grouped},{frac_part}") } else { grouped };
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

pub fn format_counts(pattern: &str, counts: &[i64]) -> String {
    let mut result = pattern.to_owned();
    for count in counts {
        if let Some(index) = result.find("%d") {
            result.replace_range(index..index + 2, &count.to_string());
        }
    }
    result
}

fn unit_symbol(code: &str) -> Option<&'static str> {
    match code.trim().to_uppercase().as_str() {
        "UNIT" => Some("u"),
        "MM" => Some("mm"),
        "CM" => Some("cm"),
        "M" => Some("m"),
        "KM" => Some("km"),
        "IN" => Some("in"),
        "FT" => Some("ft"),
        "YD" => Some("yd"),
        "MM2" => Some("mm2"),
        "CM2" => Some("cm2"),
        "M2" => Some("m2"),
        "KM2" => Some("km2"),
        "ML" => Some("ml"),
        "CL" => Some("cl"),
        "DL" => Some("dl"),
        "L" => Some("L"),
        "HL" => Some("hl"),
        "M3" => Some("m3"),
        "GAL" => Some("gal"),
        "QT" => Some("qt"),
        "PT" => Some("pt"),
        "MG" => Some("mg"),
        "G" => Some("g"),
        "KG" => Some("kg"),
        "T" => Some("t"),
        _ => None,
    }
}

fn format_number(value: f64, allow_decimals: bool) -> String {
    if !allow_decimals {
        return format!("{:.0}", value);
    }
    let mut text = format!("{value:.3}");
    while text.contains('.') && (text.ends_with('0') || text.ends_with('.')) {
        text.pop();
    }
    if text == "-0" {
        "0".to_owned()
    } else {
        text.replace('.', ",")
    }
}

pub fn quantity(value: f64, unit_code: &str) -> String {
    let code = unit_code.trim().to_uppercase();
    match unit_symbol(&code) {
        None => format_number(value, true),
        Some(symbol) if code == "UNIT" => format!("{} ({symbol})", format_number(value, false)),
        Some(symbol) => format!("{} ({symbol})", format_number(value, true)),
    }
}
