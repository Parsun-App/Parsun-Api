use uuid::Uuid;

use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::auth::preferences::domain::repository::user_preferences_repository::UserPreferencesRepository;
use crate::features::platform::auth::preferences::infrastructure::persistence::adapters::postgres_user_preferences_repository::PostgresUserPreferencesRepository;
use crate::features::platform::auth::user::application::dto::response::user_response::UserResponse;
use crate::features::platform::auth::user::application::exceptions::UserError;
use crate::features::platform::auth::user::application::mappers::user_mapper;
use crate::features::platform::auth::user::domain::repository::user_repository::UserRepository;
use crate::shared::dto::PageResponse;

pub struct ListUsersInput {
    pub actor_id: Uuid,
    pub role_id: Option<Uuid>,
    pub active: Option<bool>,
    pub search: Option<String>,
    pub page: i64,
    pub size: i64,
    pub order_by: String,
    pub order_dir: String,
}

pub async fn execute<R: UserRepository>(
    repository: &R,
    input: ListUsersInput,
) -> Result<PageResponse<UserResponse>, UserError> {
    access_service::require_permission(input.actor_id, "USERS", "VIEW_LIST").await?;
    let effective_active = input.active.unwrap_or(true);
    let search = input
        .search
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    let page = input.page.max(0);
    let size = if input.size <= 0 { 10 } else { input.size.min(1000) };
    let order_by = match input.order_by.as_str() {
        "userName" | "email" | "roleName" | "firstName" | "lastName" | "createdAt" => input.order_by.as_str(),
        _ => "userName",
    };
    let order_dir = if input.order_dir.eq_ignore_ascii_case("desc") {
        "desc"
    } else {
        "asc"
    };
    let (users, total) = repository
        .find_all_with_filters(
            search.as_deref(),
            input.role_id,
            Some(effective_active),
            Some(input.actor_id),
            page,
            size,
            order_by,
            order_dir,
        )
        .await?;
    let ids: Vec<Uuid> = users.iter().map(|user| user.id).collect();
    let ids_with_records = repository.find_ids_with_associated_records(&ids).await?;
    let languages = PostgresUserPreferencesRepository::new().languages_for(&ids).await?;
    let content = users
        .iter()
        .map(|user| {
            let deletable = !ids_with_records.contains(&user.id);
            let language = languages.get(&user.id).cloned().unwrap_or_else(|| "es".into());
            user_mapper::to_response(user, deletable, language)
        })
        .collect();
    Ok(PageResponse::new(content, total, size, page))
}
