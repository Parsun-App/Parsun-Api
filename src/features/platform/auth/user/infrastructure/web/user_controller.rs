use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::platform::auth::user::application::delete::use_case::delete_user_use_case;
use crate::features::platform::auth::user::application::dto::response::user_response::UserResponse;
use crate::features::platform::auth::user::application::email::request::update_user_email_request::UpdateUserEmailRequest;
use crate::features::platform::auth::user::application::email::use_case::update_user_email_use_case;
use crate::features::platform::auth::user::application::exceptions::UserError;
use crate::features::platform::auth::user::application::password::request::update_user_password_request::UpdateUserPasswordRequest;
use crate::features::platform::auth::user::application::password::use_case::update_user_password_use_case;
use crate::features::platform::auth::user::application::queries::use_case::get_all_users_use_case::{
    self, ListUsersInput,
};
use crate::features::platform::auth::user::application::queries::use_case::get_user_by_id_use_case;
use crate::features::platform::auth::user::application::register::request::register_user_request::RegisterUserRequest;
use crate::features::platform::auth::user::application::register::use_case::register_user_use_case;
use crate::features::platform::auth::user::application::update::request::update_user_request::UpdateUserRequest;
use crate::features::platform::auth::user::application::update::use_case::update_user_use_case;
use crate::features::platform::auth::user::infrastructure::persistence::adapters::postgres_user_repository::PostgresUserRepository;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListUsersQuery {
    pub role_id: Option<Uuid>,
    pub active: Option<bool>,
    pub search: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
}

fn to_http(error: UserError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, UserError::Validation(format!("Invalid user id: {raw}")))
    })
}

fn repository() -> PostgresUserRepository {
    PostgresUserRepository::new()
}

pub async fn list(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<ListUsersQuery>,
) -> laravel::Result<Json<PageResponse<UserResponse>>> {
    let input = ListUsersInput {
        actor_id: user.id,
        role_id: query.role_id,
        active: query.active,
        search: query.search,
        page: query.page.unwrap_or(0),
        size: query.size.unwrap_or(10),
        order_by: query.order_by.unwrap_or_else(|| "userName".into()),
        order_dir: query.order_dir.unwrap_or_else(|| "asc".into()),
    };
    let response = get_all_users_use_case::execute(&repository(), input)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn find(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<UserResponse>> {
    let id = parse_id(id)?;
    let response = get_user_by_id_use_case::execute(&repository(), user.id, id)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<RegisterUserRequest>,
) -> laravel::Result<Created<UserResponse>> {
    let response = register_user_use_case::execute(&repository(), user.id, request)
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub async fn update(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdateUserRequest>,
) -> laravel::Result<Json<UserResponse>> {
    let id = parse_id(id)?;
    let response = update_user_use_case::execute(&repository(), user.id, id, request)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn delete(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    delete_user_use_case::execute(&repository(), user.id, id)
        .await
        .map_err(to_http)?;
    Ok(NoContent)
}

pub async fn update_email(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdateUserEmailRequest>,
) -> laravel::Result<Json<UserResponse>> {
    let id = parse_id(id)?;
    let response = update_user_email_use_case::execute(&repository(), user.id, id, request)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn update_password(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdateUserPasswordRequest>,
) -> laravel::Result<Json<UserResponse>> {
    let id = parse_id(id)?;
    let response = update_user_password_use_case::execute(&repository(), user.id, id, request)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}
