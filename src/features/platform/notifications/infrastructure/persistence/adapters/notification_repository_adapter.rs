use laravel::db;
use uuid::Uuid;

use crate::features::platform::notifications::domain::entity::notification::Notification;
use crate::features::platform::notifications::domain::repository::notification_repository::NotificationRepository;
use crate::features::platform::notifications::infrastructure::messaging::notification_broadcaster;

#[derive(Debug, db::FromRow)]
struct NotificationRow {
    id: Uuid,
    user_id: Option<Uuid>,
    customer_id: Option<Uuid>,
    kind: String,
    title: String,
    message: String,
    title_key: Option<String>,
    message_key: Option<String>,
    #[db(json)]
    message_arguments: Option<Vec<String>>,
    reference_type: Option<String>,
    reference_id: Option<Uuid>,
    is_read: bool,
    read_at: Option<String>,
    created_at: String,
}

impl NotificationRow {
    fn into_domain(self) -> Notification {
        Notification {
            id: self.id,
            user_id: self.user_id,
            customer_id: self.customer_id,
            kind: self.kind,
            title: self.title,
            message: self.message,
            title_key: self.title_key,
            message_key: self.message_key,
            message_arguments: self.message_arguments.unwrap_or_default(),
            reference_type: self.reference_type,
            reference_id: self.reference_id,
            is_read: self.is_read,
            read_at: self.read_at,
            created_at: self.created_at,
        }
    }
}

const SELECT_NOTIFICATION: &str = "SELECT n.id, n.user_id, n.customer_id, n.type AS kind, n.title,
        n.message, n.title_key, n.message_key, n.message_arguments,
        n.reference_type, n.reference_id, n.is_read,
        to_char(n.read_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS read_at,
        to_char(n.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at
    FROM notifications n";

#[derive(Debug, Clone, Default)]
pub struct NotificationRepositoryAdapter;

impl NotificationRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl NotificationRepository for NotificationRepositoryAdapter {
    async fn find_by_user_id(&self, user_id: Uuid) -> laravel::Result<Vec<Notification>> {
        let rows: Vec<NotificationRow> = db::query!(
            "SELECT n.id, n.user_id, n.customer_id, n.type AS kind, n.title,
                    n.message, n.title_key, n.message_key, n.message_arguments,
                    n.reference_type, n.reference_id, n.is_read,
                    to_char(n.read_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS read_at,
                    to_char(n.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at
             FROM notifications n WHERE n.user_id = {user_id}
             ORDER BY n.created_at DESC"
        )
        .select_as()
        .await?;
        Ok(rows.into_iter().map(NotificationRow::into_domain).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> laravel::Result<Option<Notification>> {
        let row: Option<NotificationRow> = db::query!(
            "SELECT n.id, n.user_id, n.customer_id, n.type AS kind, n.title,
                    n.message, n.title_key, n.message_key, n.message_arguments,
                    n.reference_type, n.reference_id, n.is_read,
                    to_char(n.read_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS read_at,
                    to_char(n.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at
             FROM notifications n WHERE n.id = {id}"
        )
        .select_one_as()
        .await?;
        Ok(row.map(NotificationRow::into_domain))
    }

    async fn count_unread_by_user_id(&self, user_id: Uuid) -> laravel::Result<i64> {
        let count: i64 = db::query!("SELECT COUNT(*) FROM notifications WHERE user_id = {user_id} AND is_read = false")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(count)
    }

    async fn mark_as_read(&self, id: Uuid) -> laravel::Result<()> {
        db::query!(
            "UPDATE notifications SET is_read = true, read_at = COALESCE(read_at, CURRENT_TIMESTAMP)
             WHERE id = {id}"
        )
        .update()
        .await?;
        Ok(())
    }

    async fn mark_all_as_read_by_user_id(&self, user_id: Uuid) -> laravel::Result<()> {
        db::query!(
            "UPDATE notifications SET is_read = true, read_at = COALESCE(read_at, CURRENT_TIMESTAMP)
             WHERE user_id = {user_id} AND is_read = false"
        )
        .update()
        .await?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    async fn notify_admins(
        &self,
        kind: &str,
        title: &str,
        message: &str,
        title_key: Option<&str>,
        message_key: Option<&str>,
        message_arguments: &[String],
        reference_type: &str,
        reference_id: Uuid,
    ) -> laravel::Result<()> {
        let arguments = serde_json::to_string(message_arguments).unwrap_or_else(|_| "[]".to_owned());
        let rows: Vec<NotificationRow> = db::query!(
            "INSERT INTO notifications (id, user_id, type, title, message, title_key, message_key,
                                        message_arguments, reference_type, reference_id, is_read, created_at)
             SELECT gen_random_uuid(), u.id, {kind}, {title}, {message}, {title_key}, {message_key},
                    {arguments}::jsonb, {reference_type}, {reference_id}, false, CURRENT_TIMESTAMP
             FROM users u
             WHERE u.active = true
             RETURNING id, user_id, customer_id, type AS kind, title, message, title_key, message_key,
                       message_arguments, reference_type, reference_id, is_read,
                       to_char(read_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS read_at,
                       to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at"
        )
        .insert_returning_all_as()
        .await?;
        for row in rows {
            let notification = row.into_domain();
            let Some(user_id) = notification.user_id else {
                continue;
            };
            let payload = notification_broadcaster::notification_payload(
                notification.id,
                &notification.kind,
                &notification.title,
                &notification.message,
                notification.reference_type.as_deref(),
                notification.reference_id,
                notification.is_read,
                &notification.created_at,
                notification.read_at.as_deref(),
            );
            notification_broadcaster::publish(
                notification_broadcaster::user_destination(user_id),
                payload,
            );
        }
        Ok(())
    }
}
