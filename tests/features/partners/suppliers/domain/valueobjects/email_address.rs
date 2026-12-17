use app::features::partners::suppliers::domain::entity::supplier::SupplierError;
use app::features::partners::suppliers::domain::valueobjects::email_address::EmailAddress;

#[test]
fn normalizes_and_validates_email() {
    assert_eq!(
        EmailAddress::new("  User@Example.COM ").expect("email").value(),
        "user@example.com"
    );
    for raw in ["", " ", "no-at", "a@b", "a@b.c", "a@@b.com"] {
        assert!(
            matches!(EmailAddress::new(raw), Err(SupplierError::Validation(_))),
            "{raw}"
        );
    }
}
