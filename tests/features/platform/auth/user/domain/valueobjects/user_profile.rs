use app::features::platform::auth::user::domain::valueobjects::user_profile::{Address, UserProfile, validate_text};

#[test]
fn validate_text_trims_and_enforces_limits() {
    assert_eq!(validate_text(None, 10, false).expect("optional"), None);
    assert!(validate_text(None, 10, true).is_err());
    assert!(validate_text(Some("  "), 10, true).is_err());
    assert_eq!(
        validate_text(Some("  hello  "), 10, false).expect("trimmed"),
        Some("hello".to_owned())
    );
    assert!(validate_text(Some(&"x".repeat(11)), 10, false).is_err());
}

#[test]
fn address_validated_trims_and_checks_field_lengths() {
    let address = Address::validated(
        Some("  Main St  "),
        Some(" Caracas "),
        Some("DC"),
        Some("Venezuela"),
        Some(" 1010 "),
    )
    .expect("address");

    assert_eq!(address.street.as_deref(), Some("Main St"));
    assert_eq!(address.city.as_deref(), Some("Caracas"));
    assert_eq!(address.region.as_deref(), Some("DC"));
    assert_eq!(address.country.as_deref(), Some("Venezuela"));
    assert_eq!(address.postal_code.as_deref(), Some("1010"));

    assert!(Address::validated(Some(&"s".repeat(201)), None, None, None, None).is_err());
    assert!(Address::validated(None, Some(&"c".repeat(101)), None, None, None).is_err());
    assert!(Address::validated(None, None, Some(&"r".repeat(101)), None, None).is_err());
    assert!(Address::validated(None, None, None, Some(&"c".repeat(101)), None).is_err());
    assert!(Address::validated(None, None, None, None, Some(&"p".repeat(21))).is_err());
}

#[test]
fn profile_requires_first_and_last_name() {
    assert!(UserProfile::validated(None, Some("Doe"), None, None).is_err());
    assert!(UserProfile::validated(Some("John"), None, None, None).is_err());
    assert!(UserProfile::validated(Some("   "), Some("Doe"), None, None).is_err());

    let profile = UserProfile::validated(Some(" John "), Some(" Doe "), None, None).expect("profile");
    assert_eq!(profile.first_name, "John");
    assert_eq!(profile.last_name, "Doe");
    assert_eq!(profile.phone, None);
}

#[test]
fn profile_normalizes_valid_phone_numbers() {
    let profile = UserProfile::validated(Some("John"), Some("Doe"), None, Some("+58 (212) 555-1234")).expect("profile");
    assert_eq!(profile.phone.as_deref(), Some("+582125551234"));

    let profile = UserProfile::validated(Some("John"), Some("Doe"), None, Some("   ")).expect("profile");
    assert_eq!(profile.phone, None);
}

#[test]
fn profile_rejects_invalid_phone_numbers() {
    for phone in ["12345", "1234567890123456", "abc123456", "++581234567", "58+1234567"] {
        assert!(
            UserProfile::validated(Some("John"), Some("Doe"), None, Some(phone)).is_err(),
            "should reject {phone}"
        );
    }
}
