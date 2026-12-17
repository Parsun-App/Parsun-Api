use app::features::catalog::categories::application::exceptions::CategoryError;
use app::features::catalog::categories::domain::entity::Category;

#[test]
fn create_trims_name_and_starts_active() {
    let category = Category::create("  Gross Sales  ", Some("Storefront items")).expect("category");
    assert_eq!(category.name(), "Gross Sales");
    assert_eq!(category.description(), Some("Storefront items"));
    assert!(category.active());
    assert!(!category.id().is_nil());
}

#[test]
fn create_rejects_blank_or_short_names() {
    for name in ["", "   ", "a"] {
        let error = Category::create(name, None).expect_err("invalid name");
        assert!(matches!(error, CategoryError::Validation(_)));
    }
}

#[test]
fn create_rejects_names_over_100_characters() {
    let name = "x".repeat(101);
    let error = Category::create(&name, None).expect_err("long name");
    assert!(matches!(error, CategoryError::Validation(_)));
}

#[test]
fn create_rejects_description_over_300_characters() {
    let description = "d".repeat(301);
    let error = Category::create("Supplies", Some(&description)).expect_err("long description");
    assert!(matches!(error, CategoryError::Validation(_)));
}

#[test]
fn update_replaces_fields_and_active_flag() {
    let mut category = Category::create("Original", Some("Desc")).expect("category");
    category
        .update("Updated", Some("New desc"), Some(false))
        .expect("updated");
    assert_eq!(category.name(), "Updated");
    assert_eq!(category.description(), Some("New desc"));
    assert!(!category.active());
}

#[test]
fn update_rejects_invalid_name_without_mutating() {
    let mut category = Category::create("Original", Some("Desc")).expect("category");
    let error = category
        .update("", Some("Ignored"), Some(false))
        .expect_err("invalid update");
    assert!(matches!(error, CategoryError::Validation(_)));
    assert_eq!(category.name(), "Original");
    assert!(category.active());
}

#[test]
fn deactivate_sets_active_false() {
    let mut category = Category::create("Supplies", None).expect("category");
    category.deactivate();
    assert!(!category.active());
}
