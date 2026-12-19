use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::shared::utils::current_date;

pub async fn resolve_report_date(raw: Option<String>) -> FinanceResult<String> {
    let Some(raw) = raw
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
    else {
        return current_date().await;
    };
    if !is_valid_date(&raw) {
        return Err(FinanceError::Validation(format!(
            "Invalid date '{raw}'. Expected format YYYY-MM-DD."
        )));
    }
    Ok(raw)
}

fn is_valid_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let year_ok = bytes[0..4].iter().all(u8::is_ascii_digit);
    let month_ok = bytes[5..7].iter().all(u8::is_ascii_digit);
    let day_ok = bytes[8..10].iter().all(u8::is_ascii_digit);
    if !(year_ok && month_ok && day_ok) {
        return false;
    }
    let month: u32 = value[5..7].parse().unwrap_or(0);
    let day: u32 = value[8..10].parse().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}
