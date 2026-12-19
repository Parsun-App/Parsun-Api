use laravel::event::{Event, listener};

use crate::features::platform::notifications::domain::events::admin_notification_requested::AdminNotificationRequested;
use crate::features::platform::notifications::domain::repository::notification_repository::NotificationRepository;
use crate::features::platform::notifications::infrastructure::persistence::adapters::notification_repository_adapter::NotificationRepositoryAdapter;

#[listener]
pub async fn create_admin_notifications(event: Event<AdminNotificationRequested>) -> laravel::Result<()> {
    let repository = NotificationRepositoryAdapter::new();
    repository
        .notify_admins(
            &event.kind,
            &event.title,
            &event.message,
            event.title_key.as_deref(),
            event.message_key.as_deref(),
            &event.message_arguments,
            &event.reference_type,
            event.reference_id,
        )
        .await
}
