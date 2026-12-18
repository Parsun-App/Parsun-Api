use crate::features::platform::auth::authorization::application::exceptions::AccessError;
pub use crate::features::platform::auth::department::application::dto::query::department_query::DepartmentListQuery;
use crate::features::platform::auth::department::application::use_case::manage_departments_use_case as use_case;
use crate::features::platform::auth::department::infrastructure::persistence::adapters::postgres_access_repository::PostgresAccessRepository;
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
        crate::shared::infrastructure::i18n::http_error(
            400,
            AccessError::Validation(format!("Invalid department id: {raw}")),
        )
    })
}

pub(crate) fn repository() -> PostgresAccessRepository {
    PostgresAccessRepository::new()
}
