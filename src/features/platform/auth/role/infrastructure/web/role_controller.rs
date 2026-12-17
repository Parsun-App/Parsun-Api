use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::platform::auth::authorization::application::exceptions::AccessError;
use crate::features::platform::auth::role::application::use_case::manage_roles_use_case as use_case;
use crate::features::platform::auth::role::infrastructure::persistence::adapters::postgres_access_repository::PostgresAccessRepository;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
pub struct RoleListQuery {
    pub action: Option<String>,
}

fn to_http(error: AccessError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, AccessError::Validation(format!("Invalid role id: {raw}")))
    })
}

fn repository() -> PostgresAccessRepository { PostgresAccessRepository::new() }

pub async fn list(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<RoleListQuery>,
) -> laravel::Result<Json<Vec<serde_json::Value>>> {
    let items = use_case::list(&repository(), user.id, query.action.as_deref())
        .await
        .map_err(to_http)?;
    Ok(Json(items.iter().map(use_case::role_value).collect()))
}

pub async fn options(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<Vec<use_case::RoleOption>>> {
    let items = use_case::options(&repository(), user.id).await.map_err(to_http)?;
    Ok(Json(items))
}

pub async fn find(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<serde_json::Value>> {
    let id = parse_id(id)?;
    let role = use_case::find(&repository(), user.id, id).await.map_err(to_http)?;
    Ok(Json(use_case::role_value(&role)))
}

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<use_case::RoleRequest>,
) -> laravel::Result<Created<serde_json::Value>> {
    let role = use_case::save(&repository(), user.id, None, request)
        .await
        .map_err(to_http)?;
    Ok(Created(use_case::role_value(&role)))
}

pub async fn update(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<use_case::RoleRequest>,
) -> laravel::Result<Json<serde_json::Value>> {
    let id = parse_id(id)?;
    let role = use_case::save(&repository(), user.id, Some(id), request)
        .await
        .map_err(to_http)?;
    Ok(Json(use_case::role_value(&role)))
}

pub async fn delete(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    use_case::delete(&repository(), user.id, id).await.map_err(to_http)?;
    Ok(NoContent)
}
