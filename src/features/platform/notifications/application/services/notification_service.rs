use uuid::Uuid;

use crate::features::platform::notifications::application::exceptions::NotificationError;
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
