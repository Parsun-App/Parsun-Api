use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;

use crate::features::portal::application::dto::response::PortalDashboardResponse;
use crate::features::portal::application::operations::use_case::GetPortalDashboardUseCase;
use crate::features::portal::infrastructure::web::{customer_id, repository, to_http};
use crate::shared::infrastructure::security::JwtUser;

pub async fn get_dashboard(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<PortalDashboardResponse>> {
    let id = customer_id(&user)?;
    let use_case = GetPortalDashboardUseCase::new(repository());
    let response = use_case.execute(id).await.map_err(to_http)?;
    Ok(Json(response))
}
