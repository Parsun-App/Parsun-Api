use app::features::platform::notifications::application::activity::services::activity_entity_catalog;

#[test]
fn contains_catalog_entities() {
    for entity in ["QUOTE", "ORDER", "INVOICE", "PRODUCT", "CUSTOMER", "USER", "COMPANY"] {
        assert!(activity_entity_catalog::contains(entity), "{entity} should be present");
    }
}

#[test]
fn rejects_unknown_entities() {
    assert!(!activity_entity_catalog::contains("UNKNOWN"));
    assert!(!activity_entity_catalog::contains("invoice"));
}
