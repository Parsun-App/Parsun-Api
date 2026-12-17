use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};

pub async fn current_timestamp() -> FinanceResult<String> {
    Ok(laravel::db::default_connection()?
        .query(laravel::db::AssertSqlSafe(
            "SELECT to_char(CURRENT_TIMESTAMP, 'YYYY-MM-DD\"T\"HH24:MI:SS')".to_string(),
        ))
        .scalar::<String>()
        .await?
        .unwrap_or_default())
}

pub async fn current_date() -> FinanceResult<String> {
    Ok(laravel::db::default_connection()?
        .query(laravel::db::AssertSqlSafe(
            "SELECT to_char(CURRENT_DATE, 'YYYY-MM-DD')".to_string(),
        ))
        .scalar::<String>()
        .await?
        .unwrap_or_default())
}

pub async fn current_year() -> FinanceResult<i32> {
    Ok(laravel::db::default_connection()?
        .query(laravel::db::AssertSqlSafe(
            "SELECT EXTRACT(YEAR FROM CURRENT_DATE)::int".to_string(),
        ))
        .scalar::<i32>()
        .await?
        .unwrap_or(2026))
}

pub fn decimal_to_f64(value: Option<laravel::numeric::Decimal>) -> f64 {
    value.and_then(|value| value.to_f64()).unwrap_or(0.0)
}

pub fn require_positive_amount(
    amount: Option<laravel::numeric::Decimal>,
    field: &str,
) -> FinanceResult<laravel::numeric::Decimal> {
    let amount = amount.ok_or_else(|| FinanceError::Validation(format!("{field} is required")))?;
    if amount <= laravel::numeric::Decimal::from(0) {
        return Err(FinanceError::Validation(format!("{field} must be greater than zero")));
    }
    Ok(amount)
}
