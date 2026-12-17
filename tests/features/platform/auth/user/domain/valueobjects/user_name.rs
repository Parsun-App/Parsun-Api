use app::features::platform::auth::user::domain::valueobjects::user_name;

#[test]
fn trims_and_accepts_valid_names() {
    assert_eq!(user_name::parse(Some("  gabriel  ")).expect("valid"), "gabriel");
    assert_eq!(user_name::parse(Some("ab")).expect("valid"), "ab");
}

#[test]
fn rejects_missing_blank_or_short_names() {
    assert!(user_name::parse(None).is_err());
    assert!(user_name::parse(Some("")).is_err());
    assert!(user_name::parse(Some("   ")).is_err());
    assert!(user_name::parse(Some("a")).is_err());
}

#[test]
fn rejects_names_over_100_characters() {
    let long = "x".repeat(101);
    assert!(user_name::parse(Some(&long)).is_err());
    let max = "x".repeat(100);
    assert_eq!(user_name::parse(Some(&max)).expect("valid").len(), 100);
}
