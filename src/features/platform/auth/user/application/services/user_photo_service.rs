use uuid::Uuid;

use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::auth::preferences::domain::repository::user_preferences_repository::UserPreferencesRepository;
use crate::features::platform::auth::preferences::infrastructure::persistence::adapters::postgres_user_preferences_repository::PostgresUserPreferencesRepository;
use crate::features::platform::auth::user::application::dto::response::user_response::UserResponse;
use crate::features::platform::auth::user::application::exceptions::UserError;
use crate::features::platform::auth::user::application::mappers::user_mapper;
use crate::features::platform::auth::user::domain::repository::user_repository::UserRepository;
use crate::features::platform::auth::user::infrastructure::persistence::adapters::postgres_user_repository::PostgresUserRepository;

fn repository() -> PostgresUserRepository {
    PostgresUserRepository::new()
}

pub async fn read_photo(user_id: Uuid) -> laravel::Result<Vec<u8>> {
    let repo = repository();
    let user = repo
        .find_by_id(user_id)
        .await?
        .ok_or_else(|| UserError::NotFound("User not found".into()))?;
    let Some(path) = user.photo_path else {
        return Err(UserError::NotFound("Photo not found".into()).into());
    };
    let disk = crate::shared::infrastructure::storage::uploads().map_err(UserError::from)?;
    let bytes = disk.get(&path).await.map_err(|_| UserError::NotFound("Photo not found".into()))?;
    Ok(bytes.to_vec())
}

async fn user_response(target_id: Uuid) -> laravel::Result<UserResponse> {
    let repo = repository();
    let user = repo
        .find_by_id(target_id)
        .await?
        .ok_or_else(|| UserError::NotFound("User not found".into()))?;
    let language = PostgresUserPreferencesRepository::new()
        .find_by_user_id(target_id)
        .await?
        .map(|preferences| preferences.language)
        .unwrap_or_else(|| "es".into());
    Ok(user_mapper::to_response(&user, true, language))
}

pub async fn upload_photo(target_id: Uuid, bytes: Vec<u8>) -> laravel::Result<UserResponse> {
    access_service::lock_administration().await?;
    if bytes.is_empty() {
        return Err(UserError::Validation("Upload a PNG or JPEG image".into()).into());
    }
    let relative = format!("users/{target_id}.png");
    let disk = crate::shared::infrastructure::storage::uploads().map_err(UserError::from)?;
    disk.put(&relative, &bytes)
        .await
        .map_err(|error| UserError::Infrastructure(error.to_string()))?;
    let repo = repository();
    repo.update_photo(target_id, Some(&relative)).await?;
    user_response(target_id).await
}

pub async fn remove_photo(target_id: Uuid) -> laravel::Result<UserResponse> {
    access_service::lock_administration().await?;
    let repo = repository();
    let existing = repo
        .find_by_id(target_id)
        .await?
        .ok_or_else(|| UserError::NotFound("User not found".into()))?;
    if let Some(path) = existing.photo_path {
        if let Ok(disk) = crate::shared::infrastructure::storage::uploads() {
            let _ = disk.delete(&path).await;
        }
    }
    repo.update_photo(target_id, None).await?;
    user_response(target_id).await
}
