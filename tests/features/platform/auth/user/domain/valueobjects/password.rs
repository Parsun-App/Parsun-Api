use app::features::platform::auth::user::domain::valueobjects::password::validate_raw_password;

#[test]
fn accepts_strong_password() {
    validate_raw_password(Some("SecurePass123!")).expect("valid");
    validate_raw_password(Some("A1b2c3d4#")).expect("valid");
}

#[test]
fn rejects_missing_or_empty_password() {
    assert!(validate_raw_password(None).is_err());
    assert!(validate_raw_password(Some("")).is_err());
}

#[test]
fn rejects_short_or_long_password() {
    assert!(validate_raw_password(Some("Ab1!")).is_err());
    let long = format!("Aa1!{}", "x".repeat(97));
    assert!(validate_raw_password(Some(&long)).is_err());
}

#[test]
fn requires_uppercase_lowercase_digit_and_special_character() {
    assert!(validate_raw_password(Some("lowercase1!")).is_err());
    assert!(validate_raw_password(Some("UPPERCASE1!")).is_err());
    assert!(validate_raw_password(Some("NoDigits!!")).is_err());
    assert!(validate_raw_password(Some("NoSpecial123")).is_err());
}
