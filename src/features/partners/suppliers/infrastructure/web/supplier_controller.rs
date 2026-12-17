use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::partners::suppliers::application::delete::use_case::delete_supplier_use_case::DeleteSupplierUseCase;
use crate::features::partners::suppliers::application::dto::response::supplier_create_response::SupplierCreateResponse;
use crate::features::partners::suppliers::application::dto::response::supplier_detail_response::SupplierDetailResponse;
use crate::features::partners::suppliers::application::dto::response::supplier_list_response::SupplierListResponse;
use crate::features::partners::suppliers::application::queries::use_case::get_supplier_use_case::GetSupplierUseCase;
use crate::features::partners::suppliers::application::queries::use_case::list_suppliers_use_case::{ListSuppliersCommand, ListSuppliersUseCase};
use crate::features::partners::suppliers::application::register::request::create_supplier_request::CreateSupplierRequest;
use crate::features::partners::suppliers::application::register::use_case::register_supplier_use_case::RegisterSupplierUseCase;
use crate::features::partners::suppliers::application::update::request::update_supplier_request::UpdateSupplierRequest;
use crate::features::partners::suppliers::application::update::use_case::update_supplier_use_case::UpdateSupplierUseCase;
use crate::features::partners::suppliers::domain::entity::supplier::SupplierError;
use crate::features::partners::suppliers::infrastructure::persistence::adapters::postgres_supplier_repository::PostgresSupplierRepository;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListSuppliersQuery {
    pub search: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub active: Option<bool>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
    pub action: Option<String>,
}

fn to_http(error: SupplierError) -> laravel::Error {
    let status = match &error {
        SupplierError::NotFound(_) => 404,
        SupplierError::HasAssociatedRecords(_) => 409,
        SupplierError::Validation(_) => 400,
        SupplierError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            SupplierError::Validation(format!("Invalid Supplier ID format: {raw}")),
        )
    })
}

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
    let current_active: Option<bool> = laravel::db::query!("SELECT active FROM suppliers WHERE id = {id}")
        .scalar::<bool>()
        .await?;
    if let Some(current_active) = current_active {
        crate::features::platform::auth::authorization::application::services::access_service::require_active_toggle_if_changed(
            user.id,
            current_active,
            request.active,
        )
        .await
        .map_err(|error| crate::shared::infrastructure::i18n::http_error(error.status(), error))?;
    }
    let use_case = UpdateSupplierUseCase::new(PostgresSupplierRepository::new());
    let response = use_case.execute(id, request).await.map_err(to_http)?;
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
