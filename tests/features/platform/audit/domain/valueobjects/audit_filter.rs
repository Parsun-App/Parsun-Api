use app::features::platform::audit::domain::valueobjects::audit_filter::AuditFilter;
use uuid::Uuid;

fn valid_filter() -> AuditFilter {
    AuditFilter {
        entity_type: Some("INVOICE".to_owned()),
        entity_id: Some(Uuid::new_v4()),
        module: None,
        actions: vec!["CONFIRM".to_owned()],
        actor_id: None,
        from: None,
        to: None,
        page: 0,
        size: 20,
    }
}

#[test]
fn accepts_entity_scoped_filter() {
    valid_filter().validate().expect("valid filter");
}

#[test]
fn accepts_module_scoped_filter_without_entity() {
    let mut filter = valid_filter();
    filter.entity_type = None;
    filter.entity_id = None;
    filter.module = Some("sales".to_owned());
    filter.validate().expect("module scoped");
}

#[test]
fn requires_entity_type_or_module_scope() {
    let mut filter = valid_filter();
    filter.entity_type = None;
    filter.entity_id = None;
    filter.module = Some("   ".to_owned());
    assert_eq!(filter.validate().expect_err("no scope"), "audit.errors.entityRequired");

    let mut filter = valid_filter();
    filter.entity_id = None;
    assert_eq!(
        filter.validate().expect_err("no entity id"),
        "audit.errors.entityRequired"
    );
}

#[test]
fn rejects_inverted_date_range() {
    let mut filter = valid_filter();
    filter.from = Some("2025-02-01".to_owned());
    filter.to = Some("2025-01-01".to_owned());
    assert_eq!(filter.validate().expect_err("range"), "audit.errors.invalidRange");
}

#[test]
fn rejects_invalid_pagination() {
    let mut filter = valid_filter();
    filter.page = -1;
    assert_eq!(filter.validate().expect_err("page"), "audit.errors.invalidPage");

    let mut filter = valid_filter();
    filter.size = 0;
    assert_eq!(
        filter.validate().expect_err("size zero"),
        "audit.errors.invalidPageSize"
    );

    let mut filter = valid_filter();
    filter.size = 201;
    assert_eq!(
        filter.validate().expect_err("size too big"),
        "audit.errors.invalidPageSize"
    );
}
