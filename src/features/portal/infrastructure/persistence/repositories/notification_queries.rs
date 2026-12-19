use laravel::db;
use laravel::db::AssertSqlSafe;
use uuid::Uuid;

use crate::features::portal::application::domain::entity::Notification;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::infrastructure::persistence::entities::NotificationRow;

fn to_domain(row: NotificationRow) -> Notification {
    Notification {
        id: row.id,
        kind: row.kind,
        title: row.title,
        message: row.message,
        title_key: row.title_key,
        message_key: row.message_key,
        message_arguments: row.message_arguments.unwrap_or_default(),
        reference_type: row.reference_type,
        reference_id: row.reference_id,
        is_read: row.is_read,
        created_at: row.created_at,
        read_at: row.read_at,
    }
}

pub async fn list_notifications(customer_id: Uuid, unread: Option<bool>) -> Result<Vec<Notification>, PortalError> {
    let sql = "SELECT n.id, n.type AS kind, n.title, n.message, n.title_key, n.message_key, n.message_arguments, n.reference_type, n.reference_id, n.is_read,
                      to_char(n.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                      to_char(n.read_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS read_at
               FROM notifications n
               WHERE n.customer_id = $1 AND ($2::boolean IS NULL OR n.is_read <> $2)
               ORDER BY n.created_at DESC";
    let connection = db::default_connection()?;
    let rows: Vec<NotificationRow> = connection
        .query(AssertSqlSafe(sql))
        .bind(customer_id)
        .bind(unread)
        .select_as()
        .await?;
    Ok(rows.into_iter().map(to_domain).collect())
}

pub async fn count_unread_notifications(customer_id: Uuid) -> Result<i64, PortalError> {
    let count: i64 =
        db::query!("SELECT COUNT(*) FROM notifications WHERE customer_id = {customer_id} AND is_read = false")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
    Ok(count)
}

pub async fn mark_notification_read(id: Uuid, customer_id: Uuid) -> Result<Option<Notification>, PortalError> {
    db::query!(
        "UPDATE notifications
         SET is_read = true, read_at = COALESCE(read_at, CURRENT_TIMESTAMP)
         WHERE id = {id} AND customer_id = {customer_id}"
    )
    .update()
    .await?;
    let row: Option<NotificationRow> = db::query!(
        "SELECT n.id, n.type AS kind, n.title, n.message, n.title_key, n.message_key, n.message_arguments, n.reference_type, n.reference_id, n.is_read,
                to_char(n.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                to_char(n.read_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS read_at
         FROM notifications n
         WHERE n.id = {id} AND n.customer_id = {customer_id}"
    )
    .select_one_as()
    .await?;
    Ok(row.map(to_domain))
}

pub async fn create_customer_notification(
    customer_id: Uuid,
    kind: &str,
    title_key: &str,
    message_key: &str,
    arguments: &[String],
    reference_type: &str,
    reference_id: Uuid,
) -> laravel::Result<Option<Notification>> {
    let arguments = serde_json::to_string(arguments).unwrap_or_else(|_| "[]".to_owned());
    let row: Option<NotificationRow> = db::query!(
        "INSERT INTO notifications (id, customer_id, type, title, message, title_key, message_key,
                                    message_arguments, reference_type, reference_id, is_read, created_at)
         VALUES (gen_random_uuid(), {customer_id}, {kind}, {title_key}, {message_key}, {title_key},
                 {message_key}, {arguments}::jsonb, {reference_type}, {reference_id}, false,
                 CURRENT_TIMESTAMP)
         RETURNING id, type AS kind, title, message, title_key, message_key, message_arguments,
                   reference_type, reference_id, is_read,
                   to_char(read_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS read_at,
                   to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at"
    )
    .insert_returning_as()
    .await?;
    Ok(row.map(to_domain))
}

pub async fn mark_all_notifications_read(customer_id: Uuid) -> Result<(), PortalError> {
    db::query!(
        "UPDATE notifications
         SET is_read = true, read_at = COALESCE(read_at, CURRENT_TIMESTAMP)
         WHERE customer_id = {customer_id} AND is_read = false"
    )
    .update()
    .await?;
    Ok(())
}
