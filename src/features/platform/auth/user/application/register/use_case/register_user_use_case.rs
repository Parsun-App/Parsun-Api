use uuid::Uuid;

use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::auth::preferences::domain::entity::user_preferences::UserPreferences;
use crate::features::platform::auth::preferences::domain::repository::user_preferences_repository::UserPreferencesRepository;
use crate::features::platform::auth::preferences::domain::valueobjects::supported_language;
use crate::features::platform::auth::preferences::infrastructure::persistence::adapters::postgres_user_preferences_repository::PostgresUserPreferencesRepository;
use crate::features::platform::auth::user::application::dto::response::user_response::UserResponse;
use crate::features::platform::auth::user::application::exceptions::UserError;
use crate::features::platform::auth::user::application::mappers::user_mapper;
use crate::features::platform::auth::user::application::register::request::register_user_request::{profile_of, RegisterUserRequest};
use crate::features::platform::auth::user::domain::entity::user::User;
use crate::features::platform::auth::user::domain::repository::user_repository::UserRepository;
use crate::features::platform::auth::user::domain::valueobjects::{email, password as password_vo, user_name};

pub async fn execute<R: UserRepository>(
    repository: &R,
    actor_id: Uuid,
    request: RegisterUserRequest,
) -> Result<UserResponse, UserError> {
    let language = supported_language::require(request.language.as_deref()).map_err(UserError::Validation)?;
    let profile = profile_of(
        request.first_name.as_deref(),
        request.last_name.as_deref(),
        request.address.as_ref(),
        request.phone.as_deref(),
    )
    .map_err(UserError::Validation)?;
    let role_id = request
        .role_id
        .ok_or_else(|| UserError::Validation("Role and department are required".into()))?;
    let department_id = request
        .department_id
        .ok_or_else(|| UserError::Validation("Role and department are required".into()))?;
    let email_value = email::parse(request.email.as_deref()).map_err(UserError::Validation)?;
    let user_name_value = user_name::parse(request.user_name.as_deref()).map_err(UserError::Validation)?;
    password_vo::validate_raw_password(request.password.as_deref()).map_err(UserError::Validation)?;

    access_service::lock_administration().await?;
    access_service::require_permission(actor_id, "USERS", "CREATE").await?;
    access_service::validate_assignment(actor_id, role_id, department_id).await?;
    if repository.exists_by_email(&email_value).await? {
        return Err(UserError::Conflict(format!(
            "Email already registered: {}",
            request.email.unwrap_or_default()
        )));
    }
    let raw_password = request.password.unwrap_or_default();
    let hash = laravel::hash::make(&raw_password).await?.as_str().to_owned();
    let user = User {
        id: Uuid::new_v4(),
        email: email_value,
        user_name: user_name_value,
        password_hash: hash,
        role: "OPERATOR".into(),
        active: true,
        email_verified: false,
        first_name: profile.first_name,
        last_name: profile.last_name,
        address: profile.address,
        phone: profile.phone,
        role_id,
        department_id,
        role_name: None,
        department_name: None,
        created_at: String::new(),
        updated_at: String::new(),
        photo_path: None,
    };
    let saved = repository.save(&user, true).await?;
    let preferences = UserPreferences::defaults()
        .with_language(&language)
        .map_err(UserError::Validation)?;
    PostgresUserPreferencesRepository::new()
        .save(saved.id, &preferences)
        .await?;
    Ok(user_mapper::to_response(&saved, true, language))
}
