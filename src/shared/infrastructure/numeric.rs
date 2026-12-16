use laravel::numeric::Decimal;
use serde_json::Value;

pub fn decimal_json(value: &Decimal) -> Value {
    serde_json::from_str(&value.to_string()).unwrap_or(Value::Null)
}

pub fn parse_decimal(raw: &str) -> Result<Decimal, String> {
    raw.trim()
        .parse::<Decimal>()
        .map_err(|_| format!("Invalid decimal value: {raw}"))
}
