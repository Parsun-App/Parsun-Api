use laravel::numeric::Decimal;
use serde::{Serialize, Serializer};

pub fn serialize_decimal<S: Serializer>(
    value: &Decimal,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serialize_decimal_ref(value, serializer)
}

pub fn serialize_option_decimal<S: Serializer>(
    value: &Option<Decimal>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match value {
        Some(value) => serialize_decimal_ref(value, serializer),
        None => serializer.serialize_none(),
    }
}

fn serialize_decimal_ref<S: Serializer>(
    value: &Decimal,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let text = value.to_string();
    match serde_json::from_str::<serde_json::Number>(&text) {
        Ok(number) => number.serialize(serializer),
        Err(_) => serializer.serialize_str(&text),
    }
}
