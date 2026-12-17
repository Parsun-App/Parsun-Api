use app::features::inventory::warehouses::stock::domain::valueobjects::reference_type::ReferenceType;

#[test]
fn parses_and_renders_reference_types() {
    let cases = [
        ("ORDER", ReferenceType::Order),
        ("invoice", ReferenceType::Invoice),
        ("Return", ReferenceType::Return),
        ("TRANSFER", ReferenceType::Transfer),
        ("purchase", ReferenceType::Purchase),
        ("PURCHASE_RETURN", ReferenceType::PurchaseReturn),
        ("MANUAL", ReferenceType::Manual),
    ];
    for (raw, expected) in cases {
        assert_eq!(ReferenceType::parse(raw), Some(expected));
        assert_eq!(expected.as_str(), raw.to_uppercase());
    }
    assert_eq!(ReferenceType::parse("UNKNOWN"), None);
    assert_eq!(ReferenceType::parse("  "), None);
}
