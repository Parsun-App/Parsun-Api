use app::features::platform::auth::preferences::domain::valueobjects::supported_language::{require, require_value};

#[test]
fn defaults_to_spanish_when_language_is_missing() {
    assert_eq!(require(None).expect("default"), "es");
}

#[test]
fn accepts_spanish_and_english() {
    assert_eq!(require(Some("es")).expect("es"), "es");
    assert_eq!(require(Some("en")).expect("en"), "en");
    assert_eq!(require_value("en").expect("en"), "en");
}

#[test]
fn rejects_unsupported_languages() {
    assert!(require(Some("fr")).is_err());
    assert!(require(Some("ES")).is_err());
    assert!(require_value("pt").is_err());
}
