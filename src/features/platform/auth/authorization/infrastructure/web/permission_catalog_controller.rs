use laravel::http::Json;
use laravel::prelude::*;

use crate::features::platform::auth::authorization::domain::services::permission_catalog::all_permissions;

pub async fn catalog() -> Json<Vec<String>> {
    Json(all_permissions())
}
