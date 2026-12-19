use std::sync::Arc;

use app::features::platform::notifications::application::listeners::admin_notification_listener;
use app::features::platform::notifications::domain::events::admin_notification_requested::AdminNotificationRequested;
use laravel::event::Event;
use laravel::testing::prelude::*;
use uuid::Uuid;

#[laravel::test]
async fn creates_admin_notification_for_every_active_user(app: Application) -> laravel::Result<()> {
    let reference_id = Uuid::new_v4();
    let event = Event::__new(Arc::new(AdminNotificationRequested {
        kind: "PAYMENT_PENDING_APPROVAL".to_owned(),
        title: "Payment pending".to_owned(),
        message: "Payment requires approval".to_owned(),
        title_key: None,
        message_key: None,
        message_arguments: Vec::new(),
        reference_type: "PAYMENT".to_owned(),
        reference_id,
    }));

    admin_notification_listener::create_admin_notifications(event)
        .await
        .expect("listener succeeded");

    let count: i64 = laravel::db::query!("SELECT COUNT(*) FROM notifications WHERE reference_id = {reference_id}")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(count, 3);

    app.assert_database_has(
        "notifications",
        json!({
            "reference_id": reference_id.to_string(),
            "reference_type": "PAYMENT",
            "type": "PAYMENT_PENDING_APPROVAL",
            "title": "Payment pending",
            "message": "Payment requires approval",
            "is_read": false
        }),
    )
    .await;
    Ok(())
}
