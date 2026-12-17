use app::features::platform::company::units::domain::valueobjects::unit_of_measure::{self, UnitOfMeasure};

#[test]
fn parses_supported_units_case_insensitively_after_trimming() {
    let kg = UnitOfMeasure::from_code("  kg ").expect("kg");
    assert_eq!(kg.code, "KG");
    assert_eq!(kg.symbol, "kg");
    assert!(kg.allows_decimals);
    assert_eq!(UnitOfMeasure::from_or_none("m2").map(|unit| unit.code), Some("M2"));
}

#[test]
fn rejects_blank_and_unknown_units() {
    let blank = UnitOfMeasure::from_code("   ").expect_err("blank");
    assert!(blank.contains("required"));
    let unknown = UnitOfMeasure::from_code("PARSEC").expect_err("unknown");
    assert!(unknown.contains("Unknown unit of measure"));
    assert!(UnitOfMeasure::from_or_none("PARSEC").is_none());
    assert!(UnitOfMeasure::from_or_none("").is_none());
}

#[test]
fn all_units_have_unique_codes_and_valid_ordinals() {
    let mut codes: Vec<&str> = unit_of_measure::ALL.iter().map(|unit| unit.code).collect();
    let total = codes.len();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(codes.len(), total);
    let unit = UnitOfMeasure::from_code("UNIT").expect("unit");
    assert_eq!(unit.ordinal(), 0);
    let lb = UnitOfMeasure::from_code("LB").expect("lb");
    assert_eq!(lb.ordinal(), total - 1);
}
