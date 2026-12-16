use app::shared::infrastructure::numeric::{decimal_json, parse_decimal};

#[test]
fn parses_trimmed_decimal_and_serializes_to_json_number() {
    let parsed = parse_decimal("  12.50 ").expect("decimal");
    assert_eq!(decimal_json(&parsed), serde_json::json!(12.5));
}

#[test]
fn rejects_invalid_decimal_text() {
    let error = parse_decimal("abc").expect_err("invalid decimal");
    assert_eq!(error, "Invalid decimal value: abc");
}
