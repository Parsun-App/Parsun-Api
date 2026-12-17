use app::features::catalog::products::domain::valueobjects::lot_type::LotType;

#[test]
fn parses_known_codes_case_insensitively() {
    assert_eq!(LotType::from_code(" box ").expect("BOX"), LotType::Box);
    assert_eq!(LotType::from_code("PACK").expect("PACK"), LotType::Pack);
    assert_eq!(LotType::from_or_null(Some("  pallet ")), Some(LotType::Pallet));
    assert_eq!(LotType::from_or_null(Some("container")), Some(LotType::Container));
    assert_eq!(LotType::from_or_null(Some("dozen")), Some(LotType::Dozen));
    assert_eq!(LotType::from_or_null(Some("pair")), Some(LotType::Pair));
    assert_eq!(LotType::from_or_null(Some("other")), Some(LotType::Other));
    assert_eq!(LotType::from_or_null(Some("bag")), Some(LotType::Bag));
    assert_eq!(LotType::from_or_null(Some("sack")), Some(LotType::Sack));
    assert_eq!(LotType::from_or_null(Some("case")), Some(LotType::Case));
    assert_eq!(LotType::from_or_null(Some("roll")), Some(LotType::Roll));
}

#[test]
fn rejects_empty_or_unknown_codes() {
    assert!(LotType::from_code("   ").is_err());
    assert!(LotType::from_code("bundle").is_err());
    assert_eq!(LotType::from_or_null(None), None);
    assert_eq!(LotType::from_or_null(Some("   ")), None);
    assert_eq!(LotType::from_or_null(Some("bundle")), None);
}

#[test]
fn exposes_code_and_spanish_label() {
    assert_eq!(LotType::Box.code(), "BOX");
    assert_eq!(LotType::Box.label(), "Caja");
    assert_eq!(LotType::Case.label(), "Caja máster");
    assert_eq!(LotType::Other.label(), "Otro");
    assert_eq!(LotType::Pack.label(), "Bulto");
    assert_eq!(LotType::Dozen.label(), "Docena");
    assert_eq!(LotType::Pair.label(), "Par");
}
