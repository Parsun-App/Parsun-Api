use app::features::catalog::price_types::application::exceptions::PriceTypeError;
use app::features::catalog::price_types::domain::entity::PriceType;

#[test]
fn create_trims_name_and_starts_active() {
    let price_type = PriceType::create("  Wholesale  ", Some("Bulk")).expect("price type");
    assert_eq!(price_type.name(), "Wholesale");
    assert_eq!(price_type.description(), Some("Bulk"));
    assert!(price_type.active());
    assert!(!price_type.id().is_nil());
}

#[test]
fn create_rejects_blank_name() {
    let error = PriceType::create("   ", None).expect_err("blank name");
    assert!(matches!(error, PriceTypeError::Validation(_)));
}

#[test]
fn create_rejects_name_over_100_characters() {
    let name = "x".repeat(101);
    let error = PriceType::create(&name, None).expect_err("long name");
    assert!(matches!(error, PriceTypeError::Validation(_)));
}

#[test]
fn create_rejects_description_over_500_characters() {
    let description = "d".repeat(501);
    let error = PriceType::create("Retail", Some(&description)).expect_err("long description");
    assert!(matches!(error, PriceTypeError::Validation(_)));
}

#[test]
fn update_replaces_fields_and_active_flag() {
    let mut price_type = PriceType::create("Retail", Some("Desc")).expect("price type");
    price_type
        .update("Wholesale", Some("New"), Some(false))
        .expect("update");
    assert_eq!(price_type.name(), "Wholesale");
    assert_eq!(price_type.description(), Some("New"));
    assert!(!price_type.active());
}

#[test]
fn update_rejects_invalid_name_without_mutating() {
    let mut price_type = PriceType::create("Retail", None).expect("price type");
    let error = price_type.update("", None, Some(false)).expect_err("invalid update");
    assert!(matches!(error, PriceTypeError::Validation(_)));
    assert_eq!(price_type.name(), "Retail");
    assert!(price_type.active());
}
