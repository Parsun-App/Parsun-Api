use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;

use crate::features::portal::application::dto::response::PortalProfileResponse;
use crate::features::portal::application::operations::use_case::GetCustomerProfileUseCase;
use crate::features::portal::infrastructure::web::{customer_id, repository, to_http};
use crate::shared::infrastructure::security::JwtUser;

pub async fn get_profile(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<PortalProfileResponse>> {
    let id = customer_id(&user)?;
    let use_case = GetCustomerProfileUseCase::new(repository());
    let response = use_case.execute(id).await.map_err(to_http)?;
    Ok(Json(response))
}
