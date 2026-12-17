use app::features::platform::auth::user::application::register::request::register_user_request::profile_of;
use app::features::platform::auth::user::domain::valueobjects::user_profile::Address;

#[test]
fn profile_of_normalizes_address_and_phone() {
    let address = Address {
        street: Some("  Main St  ".into()),
        city: Some("Caracas".into()),
        region: None,
        country: Some("Venezuela".into()),
        postal_code: Some("1010".into()),
    };

    let profile = profile_of(Some("John"), Some("Doe"), Some(&address), Some("+58 212-555-1234")).expect("profile");

    assert_eq!(profile.first_name, "John");
    assert_eq!(profile.last_name, "Doe");
    assert_eq!(
        profile.address.as_ref().and_then(|value| value.street.as_deref()),
        Some("Main St")
    );
    assert_eq!(profile.phone.as_deref(), Some("+582125551234"));
}

#[test]
fn profile_of_rejects_invalid_inputs() {
    assert!(profile_of(None, Some("Doe"), None, None).is_err());
    assert!(profile_of(Some("John"), Some("Doe"), None, Some("bad")).is_err());
}
