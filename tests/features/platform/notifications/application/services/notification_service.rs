use std::sync::Mutex;

use app::features::platform::notifications::application::exceptions::NotificationError;
use app::features::platform::notifications::application::services::notification_service;
use app::features::platform::notifications::domain::entity::notification::Notification;
use app::features::platform::notifications::domain::repository::notification_repository::NotificationRepository;
use uuid::Uuid;

#[derive(Default)]
struct FakeNotificationRepository {
    notifications: Mutex<Vec<Notification>>,
    mark_all_calls: Mutex<Vec<Uuid>>,
}

impl FakeNotificationRepository {
    fn with(notifications: Vec<Notification>) -> Self {
        Self {
            notifications: Mutex::new(notifications),
            mark_all_calls: Mutex::new(Vec::new()),
        }
    }
}

impl NotificationRepository for FakeNotificationRepository {
    async fn find_by_user_id(&self, user_id: Uuid) -> laravel::Result<Vec<Notification>> {
        Ok(self
            .notifications
            .lock()
            .expect("lock")
            .iter()
            .filter(|notification| notification.user_id == Some(user_id))
            .cloned()
            .collect())
    }

    async fn find_by_id(&self, id: Uuid) -> laravel::Result<Option<Notification>> {
        Ok(self
            .notifications
            .lock()
            .expect("lock")
            .iter()
            .find(|notification| notification.id == id)
            .cloned())
    }

    async fn count_unread_by_user_id(&self, user_id: Uuid) -> laravel::Result<i64> {
        Ok(self
            .notifications
            .lock()
            .expect("lock")
            .iter()
            .filter(|notification| notification.user_id == Some(user_id) && !notification.is_read)
            .count() as i64)
    }

    async fn mark_as_read(&self, id: Uuid) -> laravel::Result<()> {
        if let Some(notification) = self
            .notifications
            .lock()
            .expect("lock")
            .iter_mut()
            .find(|notification| notification.id == id)
        {
            notification.is_read = true;
            notification.read_at = Some("2025-01-01T10:00:00".to_owned());
        }
        Ok(())
    }

    async fn mark_all_as_read_by_user_id(&self, user_id: Uuid) -> laravel::Result<()> {
        self.mark_all_calls.lock().expect("lock").push(user_id);
        for notification in self.notifications.lock().expect("lock").iter_mut() {
            if notification.user_id == Some(user_id) {
                notification.is_read = true;
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    async fn notify_admins(
        &self,
        _kind: &str,
        _title: &str,
        _message: &str,
        _title_key: Option<&str>,
        _message_key: Option<&str>,
        _message_arguments: &[String],
        _reference_type: &str,
        _reference_id: Uuid,
    ) -> laravel::Result<()> {
        Ok(())
    }
}

fn notification(id: Uuid, user_id: Uuid, is_read: bool) -> Notification {
    Notification {
        id,
        user_id: Some(user_id),
        customer_id: None,
        kind: "ORDER_CREATED".to_owned(),
        title: "Order created".to_owned(),
        message: "Order created".to_owned(),
        title_key: None,
        message_key: None,
        message_arguments: Vec::new(),
        reference_type: Some("ORDER".to_owned()),
        reference_id: None,
        is_read,
        read_at: None,
        created_at: "2025-01-01T10:00:00".to_owned(),
    }
}

#[tokio::test]
async fn lists_notifications_and_counts_unread_for_user() {
    let user = Uuid::new_v4();
    let other = Uuid::new_v4();
    let first = Uuid::new_v4();
    let second = Uuid::new_v4();
    let repository = FakeNotificationRepository::with(vec![
        notification(first, user, false),
        notification(second, user, true),
        notification(Uuid::new_v4(), other, false),
    ]);

    let listed = notification_service::list_by_user(&repository, user)
        .await
        .expect("listed");
    assert_eq!(listed.len(), 2);
    assert_eq!(
        notification_service::count_unread(&repository, user)
            .await
            .expect("count"),
        1
    );
    assert_eq!(
        notification_service::count_unread(&repository, other)
            .await
            .expect("count"),
        1
    );
}

#[tokio::test]
async fn marks_owned_notification_as_read() {
    let user = Uuid::new_v4();
    let id = Uuid::new_v4();
    let repository = FakeNotificationRepository::with(vec![notification(id, user, false)]);

    let updated = notification_service::mark_as_read(&repository, id, user)
        .await
        .expect("marked");
    assert!(updated.is_read);
    assert!(updated.read_at.is_some());
    assert_eq!(
        notification_service::count_unread(&repository, user)
            .await
            .expect("count"),
        0
    );
}

#[tokio::test]
async fn rejects_marking_missing_or_foreign_notifications() {
    let owner = Uuid::new_v4();
    let intruder = Uuid::new_v4();
    let id = Uuid::new_v4();
    let repository = FakeNotificationRepository::with(vec![notification(id, owner, false)]);

    let foreign = notification_service::mark_as_read(&repository, id, intruder)
        .await
        .expect_err("foreign");
    assert!(matches!(foreign, NotificationError::Validation(message) if message.contains("does not belong")));
    assert!(!repository.find_by_id(id).await.expect("query").expect("exists").is_read);

    let missing = notification_service::mark_as_read(&repository, Uuid::new_v4(), owner)
        .await
        .expect_err("missing");
    assert!(matches!(missing, NotificationError::NotFound(_)));
}

#[tokio::test]
async fn marks_all_notifications_as_read_for_user() {
    let user = Uuid::new_v4();
    let other = Uuid::new_v4();
    let repository = FakeNotificationRepository::with(vec![
        notification(Uuid::new_v4(), user, false),
        notification(Uuid::new_v4(), other, false),
    ]);

    notification_service::mark_all_as_read(&repository, user)
        .await
        .expect("marked all");
    assert_eq!(repository.mark_all_calls.lock().expect("lock").as_slice(), &[user]);
    assert_eq!(
        notification_service::count_unread(&repository, user)
            .await
            .expect("count"),
        0
    );
    assert_eq!(
        notification_service::count_unread(&repository, other)
            .await
            .expect("count"),
        1
    );
}
