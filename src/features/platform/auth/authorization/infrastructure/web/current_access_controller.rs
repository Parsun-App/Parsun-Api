use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;

use crate::features::platform::auth::authorization::application::dto::response::CurrentAccess;
use crate::features::platform::auth::authorization::application::services::access_service;
use crate::shared::infrastructure::security::JwtUser;

pub async fn current(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<CurrentAccess>> {
    let response = access_service::current_access(user.id)
        .await
        .map_err(|error| crate::shared::infrastructure::i18n::http_error(error.status(), error))?;
    Ok(Json(response))
}
