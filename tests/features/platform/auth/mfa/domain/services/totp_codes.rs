use app::features::platform::auth::mfa::domain::services::totp_codes::is_valid_format;

#[test]
fn accepts_exactly_six_digits_with_optional_whitespace() {
    assert!(is_valid_format("123456"));
    assert!(is_valid_format(" 654321 "));
}

#[test]
fn rejects_non_digit_or_wrong_length_codes() {
    for code in ["", "12345", "1234567", "12345a", "12 345", "abcdef"] {
        assert!(!is_valid_format(code), "should reject {code:?}");
    }
}
