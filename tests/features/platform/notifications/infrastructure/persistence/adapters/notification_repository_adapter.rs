use app::features::platform::notifications::domain::repository::notification_repository::NotificationRepository;
use app::features::platform::notifications::infrastructure::persistence::adapters::notification_repository_adapter::NotificationRepositoryAdapter;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_id, operator_id};

#[laravel::test]
async fn notifies_admins_and_manages_read_state(app: Application) -> laravel::Result<()> {
    let repository = NotificationRepositoryAdapter::new();
    let reference_id = Uuid::new_v4();
    repository
        .notify_admins(
            "ORDER_CREATED",
            "New order",
            "Order created from portal",
            None,
            None,
            &[],
            "ORDER",
            reference_id,
        )
        .await?;

    let admin_notifications = repository.find_by_user_id(admin_id()).await?;
    assert_eq!(admin_notifications.len(), 1);
    let notification = &admin_notifications[0];
    assert_eq!(notification.kind, "ORDER_CREATED");
    assert_eq!(notification.title, "New order");
    assert_eq!(notification.reference_type.as_deref(), Some("ORDER"));
    assert_eq!(notification.reference_id, Some(reference_id));
    assert!(!notification.is_read);
    assert_eq!(repository.count_unread_by_user_id(admin_id()).await?, 1);
    assert_eq!(repository.count_unread_by_user_id(operator_id()).await?, 1);

    let found = repository.find_by_id(notification.id).await?.expect("found");
    assert_eq!(found.id, notification.id);
    assert!(repository.find_by_id(Uuid::new_v4()).await?.is_none());

    repository.mark_as_read(notification.id).await?;
    let read = repository.find_by_id(notification.id).await?.expect("read");
    assert!(read.is_read);
    assert!(read.read_at.is_some());
    assert_eq!(repository.count_unread_by_user_id(admin_id()).await?, 0);
    assert_eq!(repository.count_unread_by_user_id(operator_id()).await?, 1);

    repository.mark_all_as_read_by_user_id(operator_id()).await?;
    assert_eq!(repository.count_unread_by_user_id(operator_id()).await?, 0);
    app.assert_database_count("notifications", 3).await;
    Ok(())
}
