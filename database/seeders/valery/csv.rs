use std::io::Read;

use flate2::read::GzDecoder;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use uuid::Uuid;

pub fn load(bytes: &[u8]) -> Vec<Vec<String>> {
    let mut decoder = GzDecoder::new(bytes);
    let mut content = String::new();
    let _ = decoder.read_to_string(&mut content);
    content
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split('~').map(|value| value.trim().to_owned()).collect())
        .collect()
}

pub fn text<'a>(row: &'a [String], index: usize) -> &'a str {
    row.get(index).map(|value| value.as_str()).unwrap_or("")
}

pub fn zero() -> Decimal {
    "0".parse().unwrap()
}

pub fn expand_scientific(raw: &str) -> String {
    let value = raw.trim();
    if !value.contains('e') && !value.contains('E') {
        return value.to_owned();
    }
    let Some((mantissa, exponent)) = value.split_once(['e', 'E']) else {
        return value.to_owned();
    };
    let exp: i32 = exponent.parse().unwrap_or(0);
    let negative = mantissa.starts_with('-');
    let mantissa = mantissa.trim_start_matches(['-', '+']);
    let (int_part, frac_part) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = format!("{int_part}{frac_part}");
    let point = int_part.len() as i32 + exp;
    let body = if point <= 0 {
        format!("0.{}{}", "0".repeat((-point) as usize), digits)
    } else if point as usize >= digits.len() {
        format!("{}{}", digits, "0".repeat(point as usize - digits.len()))
    } else {
        let split = point as usize;
        format!("{}.{}", &digits[..split], &digits[split..])
    };
    if negative { format!("-{body}") } else { body }
}

pub fn decimal(row: &[String], index: usize) -> Decimal {
    let raw = expand_scientific(text(row, index));
    if raw.is_empty() {
        return zero();
    }
    raw.parse::<Decimal>().unwrap_or_else(|_| zero())
}

pub fn money(row: &[String], index: usize) -> Decimal {
    decimal(row, index).round(2)
}

pub fn int_value(raw: &str) -> i32 {
    raw.trim().parse::<i32>().unwrap_or(0)
}

pub fn timestamp(value: &str) -> Timestamp {
    value
        .parse::<Timestamp>()
        .unwrap_or_else(|_| "2026-01-01T00:00:00Z".parse().unwrap())
}

pub fn date_opt(value: &str) -> Option<Date> {
    let trimmed = value.trim();
    if trimmed.len() < 10 {
        return None;
    }
    trimmed[..10].parse::<Date>().ok()
}

pub fn date_or(value: &str, fallback: &str) -> Date {
    date_opt(value).unwrap_or_else(|| date_opt(fallback).unwrap())
}

pub fn trim(value: &str, max: usize) -> String {
    value.trim().chars().take(max).collect()
}

pub fn or_default(value: &str, fallback: &str) -> String {
    if value.trim().is_empty() {
        fallback.to_owned()
    } else {
        value.trim().to_owned()
    }
}

pub fn seed_id(key: &str) -> Uuid {
    let mut bytes = md5::compute(format!("parsun-seed:{key}").as_bytes()).0;
    bytes[6] = (bytes[6] & 0x0f) | 0x30;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Uuid::from_bytes(bytes)
}

pub fn admin_user_id() -> Uuid {
    seed_id("user.admin")
}

pub fn is_valid_rif(value: &str) -> bool {
    let chars: Vec<char> = value.chars().collect();
    if chars.len() != 11 {
        return false;
    }
    if !matches!(chars[0], 'V' | 'J' | 'G' | 'E' | 'C' | 'P') {
        return false;
    }
    if chars[1] != '-' || chars[10] != '-' {
        return false;
    }
    chars[2..10].iter().all(|c| c.is_ascii_digit()) && chars[10].is_ascii_digit()
}

pub fn is_valid_email(value: &str) -> bool {
    let mut parts = value.split('@');
    let Some(local) = parts.next() else {
        return false;
    };
    let Some(domain) = parts.next() else {
        return false;
    };
    if parts.next().is_some() || local.is_empty() {
        return false;
    }
    let Some(dot) = domain.rfind('.') else {
        return false;
    };
    dot > 0 && dot + 2 < domain.len() + 1 && domain[dot + 1..].len() >= 2
}
pub type Row = Vec<String>;
