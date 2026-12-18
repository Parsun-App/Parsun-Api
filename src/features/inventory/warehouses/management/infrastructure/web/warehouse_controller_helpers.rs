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

pub(crate) fn to_http(error: WarehouseError) -> laravel::Error {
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

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            WarehouseError::Validation(format!("Invalid warehouse id: {raw}")),
        )
    })
}
