use app::features::partners::customers::profile::domain::entity::customer::CustomerError;
use app::features::partners::customers::profile::domain::valueobjects::email_address::EmailAddress;

#[test]
fn normalizes_email_address() {
    let email = EmailAddress::new("  User.Name+tag@Example.COM ").expect("email");
    assert_eq!(email.value(), "user.name+tag@example.com");
}

#[test]
fn rejects_invalid_email_addresses() {
    for raw in [
        "",
        "  ",
        "no-at",
        "a@",
        "@b.com",
        "a@b",
        "a@b.c",
        "a@@b.com",
        "a b@c.com",
    ] {
        assert!(
            matches!(EmailAddress::new(raw), Err(CustomerError::Validation(_))),
            "{raw}"
        );
    }
}
