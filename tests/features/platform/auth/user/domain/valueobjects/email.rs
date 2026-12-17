use app::features::platform::auth::user::domain::valueobjects::email;

#[test]
fn parses_and_normalizes_valid_email() {
    assert_eq!(
        email::parse(Some("  Test.User+tag@Example.COM  ")).expect("valid"),
        "test.user+tag@example.com"
    );
    assert_eq!(
        email::parse(Some("a_b@sub.domain.co")).expect("valid"),
        "a_b@sub.domain.co"
    );
}

#[test]
fn rejects_missing_or_blank_email() {
    assert!(email::parse(None).is_err());
    assert!(email::parse(Some("")).is_err());
    assert!(email::parse(Some("   ")).is_err());
}

#[test]
fn rejects_invalid_email_formats() {
    for raw in [
        "no-at-sign",
        "@example.com",
        "user@",
        "user@example",
        "user@example.c",
        "user@example.abcdefgh",
        "user@@example.com",
        "user@exa mple.com",
        "us..er@example.com",
        ".user@example.com",
        "user.@example.com",
        "user@example..com",
    ] {
        assert!(email::parse(Some(raw)).is_err(), "should reject {raw}");
    }
}

#[test]
fn rejects_email_over_255_characters() {
    let local = "a".repeat(250);
    let raw = format!("{local}@example.com");
    let error = email::parse(Some(&raw)).expect_err("too long");
    assert!(error.contains("255"));
}
