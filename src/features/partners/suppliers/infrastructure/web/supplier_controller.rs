use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use super::supplier_controller_helpers::*;
use crate::features::partners::suppliers::application::delete::use_case::delete_supplier_use_case::DeleteSupplierUseCase;
pub use crate::features::partners::suppliers::application::dto::query::supplier_query::ListSuppliersQuery;
use crate::features::partners::suppliers::application::dto::response::supplier_create_response::SupplierCreateResponse;
use crate::features::partners::suppliers::application::dto::response::supplier_detail_response::SupplierDetailResponse;
use crate::features::partners::suppliers::application::dto::response::supplier_list_response::SupplierListResponse;
use crate::features::partners::suppliers::application::queries::use_case::get_supplier_use_case::GetSupplierUseCase;
use crate::features::partners::suppliers::application::queries::use_case::list_suppliers_use_case::{
    ListSuppliersCommand, ListSuppliersUseCase,
};
use crate::features::partners::suppliers::application::register::request::create_supplier_request::CreateSupplierRequest;
use crate::features::partners::suppliers::application::register::use_case::register_supplier_use_case::RegisterSupplierUseCase;
use crate::features::partners::suppliers::application::update::request::update_supplier_request::UpdateSupplierRequest;
use crate::features::partners::suppliers::application::update::use_case::update_supplier_use_case::UpdateSupplierUseCase;
use crate::features::partners::suppliers::domain::entity::supplier::SupplierError;
use crate::features::partners::suppliers::infrastructure::persistence::adapters::postgres_supplier_repository::PostgresSupplierRepository;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn create(
    Authenticated(_user): Authenticated<JwtUser>,
    Json(request): Json<CreateSupplierRequest>,
) -> laravel::Result<Created<SupplierCreateResponse>> {
    let use_case = RegisterSupplierUseCase::new(PostgresSupplierRepository::new());
    let response = use_case.execute(request).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListSuppliersQuery>,
) -> laravel::Result<Json<PageResponse<SupplierListResponse>>> {
    let command = ListSuppliersCommand {
        search: query.search,
        kind: query.kind,
        active: query.active,
        page: query.page.unwrap_or(0),
        size: query.size.unwrap_or(10),
        order_by: Some(query.order_by.unwrap_or_else(|| "legalName".to_owned())),
        order_dir: Some(query.order_dir.unwrap_or_else(|| "asc".to_owned())),
        action: query.action,
    };
    let use_case = ListSuppliersUseCase::new(PostgresSupplierRepository::new());
    let response = use_case.execute(command).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<SupplierDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = GetSupplierUseCase::new(PostgresSupplierRepository::new());
    let response = use_case.execute(id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn update(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdateSupplierRequest>,
) -> laravel::Result<Json<SupplierDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = UpdateSupplierUseCase::new(PostgresSupplierRepository::new());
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
    let use_case = DeleteSupplierUseCase::new(PostgresSupplierRepository::new());
    use_case.execute(id).await.map_err(to_http)?;
    Ok(NoContent)
}
