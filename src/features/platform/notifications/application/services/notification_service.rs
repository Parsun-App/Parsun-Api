use uuid::Uuid;

use crate::features::platform::notifications::application::dto::response::notification_responses::NotificationResponse;
use crate::features::platform::notifications::application::exceptions::NotificationError;
use crate::shared::infrastructure::i18n::notification::translate_notification;
use crate::features::platform::notifications::domain::entity::notification::Notification;
use crate::features::platform::notifications::domain::repository::notification_repository::NotificationRepository;

pub async fn list_by_user<R: NotificationRepository>(
    repository: &R,
    user_id: Uuid,
) -> Result<Vec<Notification>, NotificationError> {
    Ok(repository.find_by_user_id(user_id).await?)
}

pub async fn count_unread<R: NotificationRepository>(
    repository: &R,
    user_id: Uuid,
) -> Result<i64, NotificationError> {
    Ok(repository.count_unread_by_user_id(user_id).await?)
}

pub async fn mark_as_read<R: NotificationRepository>(
    repository: &R,
    id: Uuid,
    user_id: Uuid,
) -> Result<Notification, NotificationError> {
    let notification = repository
        .find_by_id(id)
        .await?
        .ok_or_else(|| NotificationError::NotFound(format!("Notification not found: {id}")))?;
    if notification.user_id != Some(user_id) {
        return Err(NotificationError::Validation(
            "Notification does not belong to the current user".into(),
        ));
    }
    repository.mark_as_read(id).await?;
    repository
        .find_by_id(id)
        .await?
        .ok_or_else(|| NotificationError::NotFound(format!("Notification not found: {id}")))
}

pub async fn mark_all_as_read<R: NotificationRepository>(
    repository: &R,
    user_id: Uuid,
) -> Result<(), NotificationError> {
    repository.mark_all_as_read_by_user_id(user_id).await?;
    Ok(())
}

fn to_response(notification: Notification) -> NotificationResponse {
    let (title, message) = translate_notification(
        &notification.title,
        &notification.message,
        notification.title_key.as_deref(),
        notification.message_key.as_deref(),
        &notification.message_arguments,
    );
    NotificationResponse {
        id: notification.id,
        kind: notification.kind,
        title,
        message,
        reference_type: notification.reference_type,
        reference_id: notification.reference_id,
        is_read: notification.is_read,
        created_at: notification.created_at,
        read_at: notification.read_at,
    }
}

pub async fn list_responses<R: NotificationRepository>(
    repository: &R,
    user_id: Uuid,
    unread: Option<bool>,
) -> Result<Vec<NotificationResponse>, NotificationError> {
    let notifications = list_by_user(repository, user_id).await?;
    Ok(notifications
        .into_iter()
        .filter(|notification| unread.is_none_or(|value| notification.is_read != value))
        .map(to_response)
        .collect())
}

pub async fn mark_as_read_response<R: NotificationRepository>(
    repository: &R,
    id: Uuid,
    user_id: Uuid,
) -> Result<NotificationResponse, NotificationError> {
    Ok(to_response(mark_as_read(repository, id, user_id).await?))
}
