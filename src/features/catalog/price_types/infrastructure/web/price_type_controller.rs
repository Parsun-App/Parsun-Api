use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use super::price_type_controller_helpers::*;
use crate::features::catalog::price_types::application::create::request::CreatePriceTypeRequest;
use crate::features::catalog::price_types::application::create::use_case::CreatePriceTypeUseCase;
use crate::features::catalog::price_types::application::delete::use_case::DeletePriceTypeUseCase;
use crate::features::catalog::price_types::application::dto::response::PriceTypeResponse;
use crate::features::catalog::price_types::application::exceptions::PriceTypeError;
use crate::features::catalog::price_types::application::queries::use_case::{
    GetPriceTypeUseCase, ListPriceTypesQuery, ListPriceTypesUseCase,
};
use crate::features::catalog::price_types::application::update::request::UpdatePriceTypeRequest;
use crate::features::catalog::price_types::application::update::use_case::UpdatePriceTypeUseCase;
use crate::features::catalog::price_types::infrastructure::persistence::adapters::PostgresPriceTypeRepository;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn create(
    Authenticated(_user): Authenticated<JwtUser>,
    Json(request): Json<CreatePriceTypeRequest>,
) -> laravel::Result<Created<PriceTypeResponse>> {
    let use_case = CreatePriceTypeUseCase::new(repository());
    Ok(Created(use_case.execute(request).await.map_err(to_http)?))
}

pub async fn list_all(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListPriceTypesQuery>,
) -> laravel::Result<Json<PageResponse<PriceTypeResponse>>> {
    let use_case = ListPriceTypesUseCase::new(repository());
    Ok(Json(use_case.execute(query).await.map_err(to_http)?))
}

pub async fn get_by_id(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<PriceTypeResponse>> {
    let id = parse_id(id)?;
    let use_case = GetPriceTypeUseCase::new(repository());
    Ok(Json(use_case.execute(id).await.map_err(to_http)?))
}

pub async fn update(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdatePriceTypeRequest>,
) -> laravel::Result<Json<PriceTypeResponse>> {
    let id = parse_id(id)?;
    let use_case = UpdatePriceTypeUseCase::new(repository());
    Ok(Json(
        use_case
            .execute_with_actor(id, request, Some(user.id))
            .await
            .map_err(to_http)?,
    ))
}

pub async fn delete(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = DeletePriceTypeUseCase::new(repository());
    use_case.execute(id).await.map_err(to_http)?;
    Ok(NoContent)
}
