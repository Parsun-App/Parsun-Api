use app::features::portal::application::domain::services::notification_service::NotificationService;

#[test]
fn exposes_notification_templates() {
    assert_eq!(NotificationService::payment_pending().0, "PAYMENT_PENDING_APPROVAL");
    assert_eq!(NotificationService::order_created().0, "ORDER_CREATED");
    assert_eq!(NotificationService::quote_created().0, "QUOTE_CREATED");
    assert_eq!(NotificationService::order_cancelled().0, "ORDER_CANCELLED");
    assert_eq!(NotificationService::quote_cancelled().0, "QUOTE_CANCELLED");
    assert_eq!(
        NotificationService::order_cancelled().1,
        "notifications.order_cancelled.title"
    );
    assert_eq!(
        NotificationService::quote_cancelled().2,
        "notifications.quote_cancelled.message"
    );
    assert!(!NotificationService::payment_pending().1.is_empty());
}
