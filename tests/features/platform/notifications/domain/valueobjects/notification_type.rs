use app::features::platform::notifications::domain::valueobjects::notification_type;

#[test]
fn recognizes_known_notification_types() {
    for kind in [
        "PAYMENT_PENDING_APPROVAL",
        "QUOTE_CREATED",
        "ORDER_CREATED",
        "QUOTE_CANCELLED",
        "ORDER_CANCELLED",
        "PAYMENT_APPROVED",
        "INVOICE_CANCELLED",
        "ACTIVITY",
    ] {
        assert!(notification_type::is_known(kind), "{kind} should be known");
    }
}

#[test]
fn rejects_unknown_or_miscased_types() {
    assert!(!notification_type::is_known("UNKNOWN"));
    assert!(!notification_type::is_known("activity"));
    assert!(!notification_type::is_known(""));
}
