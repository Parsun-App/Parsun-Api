use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::inventory::warehouses::management::application::create::request::create_warehouse_request::CreateWarehouseRequest;
use crate::features::inventory::warehouses::management::application::create::use_case::create_warehouse_use_case::CreateWarehouseUseCase;
use crate::features::inventory::warehouses::management::application::delete::use_case::delete_warehouse_use_case::DeleteWarehouseUseCase;
use crate::features::inventory::warehouses::management::application::dto::response::warehouse_detail_response::WarehouseDetailResponse;
use crate::features::inventory::warehouses::management::application::dto::response::warehouse_list_response::WarehouseListResponse;
use crate::features::inventory::warehouses::management::application::dto::response::warehouse_option_response::WarehouseOptionResponse;
use crate::features::inventory::warehouses::management::application::exceptions::WarehouseError;
use crate::features::inventory::warehouses::management::application::queries::use_case::get_warehouse_use_case::GetWarehouseUseCase;
use crate::features::inventory::warehouses::management::application::queries::use_case::list_warehouses_use_case::{ListWarehousesQuery, ListWarehousesUseCase, WarehouseOptionsQuery};
use crate::features::inventory::warehouses::management::application::update::request::update_warehouse_request::UpdateWarehouseRequest;
use crate::features::inventory::warehouses::management::application::update::use_case::update_warehouse_use_case::UpdateWarehouseUseCase;
use crate::features::inventory::warehouses::management::infrastructure::persistence::adapters::postgres_warehouse_repository::PostgresWarehouseRepository;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

fn to_http(error: WarehouseError) -> laravel::Error {
    let status = match &error {
        WarehouseError::NotFound(_) => 404,
        WarehouseError::NotActive(_) => 422,
        WarehouseError::DuplicateCode(_) => 409,
        WarehouseError::HasActiveStock(_) => 409,
        WarehouseError::HasAssociatedRecords(_) => 409,
        WarehouseError::Validation(_) => 400,
        WarehouseError::Forbidden(_) => 403,
        WarehouseError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            WarehouseError::Validation(format!("Invalid warehouse id: {raw}")),
        )
    })
}

pub async fn create(
    Authenticated(_user): Authenticated<JwtUser>,
    Json(request): Json<CreateWarehouseRequest>,
) -> laravel::Result<Created<WarehouseDetailResponse>> {
    let use_case = CreateWarehouseUseCase::new(PostgresWarehouseRepository::new());
    let response = use_case.execute(request).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn get(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<WarehouseDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = GetWarehouseUseCase::new(PostgresWarehouseRepository::new());
    let response = use_case.execute(id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn list(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListWarehousesQuery>,
) -> laravel::Result<Json<PageResponse<WarehouseListResponse>>> {
    let use_case = ListWarehousesUseCase::new(PostgresWarehouseRepository::new());
    let response = use_case.execute(query).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn options(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<WarehouseOptionsQuery>,
) -> laravel::Result<Json<Vec<WarehouseOptionResponse>>> {
    let use_case = ListWarehousesUseCase::new(PostgresWarehouseRepository::new());
    let response = use_case.execute_options(query.active).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn update(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdateWarehouseRequest>,
) -> laravel::Result<Json<WarehouseDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = UpdateWarehouseUseCase::new(PostgresWarehouseRepository::new());
    let response = use_case
        .execute_with_actor(id, request, Some(user.id))
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn delete(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = DeleteWarehouseUseCase::new(PostgresWarehouseRepository::new());
    use_case.execute(id).await.map_err(to_http)?;
    Ok(NoContent)
}
