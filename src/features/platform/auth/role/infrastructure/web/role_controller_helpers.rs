use crate::features::platform::auth::authorization::application::exceptions::AccessError;
pub use crate::features::platform::auth::role::application::dto::query::role_query::RoleListQuery;
use crate::features::platform::auth::role::application::use_case::manage_roles_use_case as use_case;
use crate::features::platform::auth::role::infrastructure::persistence::adapters::postgres_access_repository::PostgresAccessRepository;
use crate::shared::infrastructure::security::JwtUser;
use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

pub(crate) fn to_http(error: AccessError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, AccessError::Validation(format!("Invalid role id: {raw}")))
    })
}

pub(crate) fn repository() -> PostgresAccessRepository {
    PostgresAccessRepository::new()
}
