use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Json;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::features::platform::auth::authorization::application::dto::response::CurrentAccess;
use crate::features::platform::auth::authorization::domain::services::permission_catalog::all_permissions;
use crate::shared::infrastructure::security::JwtUser;

#[derive(Debug, db::FromRow)]
struct AccessRow {
    role_id: Uuid,
    role_name: String,
    department_id: Uuid,
    system_key: Option<String>,
}

#[derive(Debug, thiserror::Error, laravel::errors::Status)]
pub enum AccessError {
    #[error("User not found")]
    #[status(404)]
    UserNotFound,
}

pub async fn current(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<CurrentAccess>> {
    let id = user.id;
    let row: Option<AccessRow> = db::query!(
        "SELECT r.id AS role_id, r.name AS role_name, u.department_id, r.system_key
         FROM users u JOIN auth_roles r ON r.id = u.role_id WHERE u.id = {id}"
    )
    .select_one_as()
    .await?;
    let row = row.ok_or_else(|| crate::shared::infrastructure::i18n::http_error(404, &AccessError::UserNotFound))?;
    let system_administrator = row.system_key.as_deref().is_some_and(|key| key == "SYSTEM_ADMIN");
    let permissions = if system_administrator {
        all_permissions()
    } else {
        let role_id = row.role_id;
        db::query!("SELECT module || '_' || action AS code FROM auth_role_permissions WHERE role_id = {role_id} ORDER BY module, action")
            .select_as::<String>()
            .await?
    };
    Ok(Json(CurrentAccess {
        role_id: row.role_id,
        role_name: row.role_name,
        department_id: row.department_id,
        system_administrator,
        permissions,
    }))
}
