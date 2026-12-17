use app::features::platform::audit::domain::valueobjects::audit_entity_type;

#[test]
fn normalizes_known_entity_types() {
    assert_eq!(
        audit_entity_type::parse(Some(" invoice ")).expect("invoice"),
        Some("INVOICE".to_owned())
    );
    assert_eq!(
        audit_entity_type::parse(Some("quote")).expect("quote"),
        Some("QUOTE".to_owned())
    );
}

#[test]
fn absent_or_blank_entity_types_become_none() {
    assert_eq!(audit_entity_type::parse(None).expect("none"), None);
    assert_eq!(audit_entity_type::parse(Some("   ")).expect("blank"), None);
}

#[test]
fn rejects_unknown_entity_types() {
    let error = audit_entity_type::parse(Some("UNKNOWN")).expect_err("unknown");
    assert!(error.contains("Unknown audit entity type"));
}
