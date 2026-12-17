use app::features::platform::auth::department::domain::entity::department::{Department, validate_text};
use uuid::Uuid;

#[test]
fn new_trims_name_and_description() {
    let id = Uuid::new_v4();
    let department = Department::new(id, "  Operations  ", Some("  Field team  "), true, 3).expect("department");

    assert_eq!(department.id(), id);
    assert_eq!(department.name(), "Operations");
    assert_eq!(department.description(), Some("Field team"));
    assert!(department.active());
    assert_eq!(department.version(), 3);
}

#[test]
fn new_rejects_missing_or_blank_required_name() {
    let id = Uuid::new_v4();
    assert!(Department::new(id, "", None, true, 0).is_err());
    assert!(Department::new(id, "   ", None, true, 0).is_err());
}

#[test]
fn new_rejects_name_and_description_over_limits() {
    let id = Uuid::new_v4();
    let long_name = "n".repeat(101);
    let long_description = "d".repeat(501);

    assert!(Department::new(id, &long_name, None, true, 0).is_err());
    assert!(Department::new(id, "Operations", Some(&long_description), true, 0).is_err());
}

#[test]
fn new_accepts_missing_optional_description() {
    let department = Department::new(Uuid::new_v4(), "Sales", None, false, 0).expect("department");
    assert_eq!(department.description(), None);
    assert!(!department.active());
}

#[test]
fn reconstitute_preserves_stored_values() {
    let id = Uuid::new_v4();
    let department = Department::reconstitute(id, "Sales".to_owned(), Some("Stored".to_owned()), true, 7);

    assert_eq!(department.id(), id);
    assert_eq!(department.name(), "Sales");
    assert_eq!(department.description(), Some("Stored"));
    assert_eq!(department.version(), 7);
}

#[test]
fn validate_text_handles_optional_and_required_values() {
    assert_eq!(validate_text(None, 10, false).expect("optional"), None);
    assert_eq!(
        validate_text(Some("  value  "), 10, false).expect("trimmed"),
        Some("value".to_owned())
    );
    assert!(validate_text(None, 10, true).is_err());
    assert!(validate_text(Some("   "), 10, true).is_err());
    assert!(validate_text(Some("toolongvalue"), 5, true).is_err());
}
