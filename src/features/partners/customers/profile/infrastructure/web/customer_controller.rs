use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::partners::customers::profile::application::delete::use_case::delete_customer_use_case::DeleteCustomerUseCase;
use crate::features::partners::customers::profile::application::dto::response::customer_detail_response::CustomerDetailResponse;
use crate::features::partners::customers::profile::application::dto::response::customer_list_response::CustomerListResponse;
use crate::features::partners::customers::profile::application::get::use_case::get_customer_use_case::GetCustomerUseCase;
use crate::features::partners::customers::profile::application::list::use_case::list_customers_use_case::{ListCustomersCommand, ListCustomersUseCase};
use crate::features::partners::customers::profile::application::portal::request::change_customer_portal_password_request::ChangeCustomerPortalPasswordRequest;
use crate::features::partners::customers::profile::application::portal::use_case::change_customer_portal_password_use_case::ChangeCustomerPortalPasswordUseCase;
use crate::features::partners::customers::profile::application::register::request::create_customer_request::CreateCustomerRequest;
use crate::features::partners::customers::profile::application::register::response::customer_create_response::CustomerCreateResponse;
use crate::features::partners::customers::profile::application::register::use_case::register_customer_use_case::RegisterCustomerUseCase;
use crate::features::partners::customers::profile::application::update::request::update_customer_request::UpdateCustomerRequest;
use crate::features::partners::customers::profile::application::update::use_case::update_customer_use_case::UpdateCustomerUseCase;
use crate::features::partners::customers::profile::domain::entity::customer::CustomerError;
use crate::features::partners::customers::profile::infrastructure::persistence::adapters::postgres_customer_repository::PostgresCustomerRepository;
use crate::features::partners::customers::warehouse_access::infrastructure::persistence::adapters::postgres_customer_warehouse_access_repository::PostgresCustomerWarehouseAccessRepository;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListCustomersQuery {
    pub search: Option<String>,
    pub rif: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub active: Option<bool>,
    pub portal_access: Option<bool>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
    pub action: Option<String>,
}

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct PickerCustomersQuery {
    pub search: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
}

fn to_http(error: CustomerError) -> laravel::Error {
    let status = match &error {
        CustomerError::NotFound(_) => 404,
        CustomerError::DuplicateRif(_) => 409,
        CustomerError::HasAssociatedRecords(_) => 409,
        CustomerError::WarehouseNotFound(_) => 404,
        CustomerError::Validation(_) => 400,
        CustomerError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            CustomerError::Validation(format!("Invalid Customer ID format: {raw}")),
        )
    })
}

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<CreateCustomerRequest>,
) -> laravel::Result<Created<CustomerCreateResponse>> {
    let use_case = RegisterCustomerUseCase::new(
        PostgresCustomerRepository::new(),
        PostgresCustomerWarehouseAccessRepository::new(),
    );
    let response = use_case.execute(request, user.id).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListCustomersQuery>,
) -> laravel::Result<Json<PageResponse<CustomerListResponse>>> {
    let command = ListCustomersCommand {
        search: query.search,
        rif: query.rif,
        kind: query.kind,
        active: query.active,
        portal_access: query.portal_access,
        has_active_warehouse: None,
        page: query.page.unwrap_or(0),
        size: query.size.unwrap_or(10),
        order_by: Some(query.order_by.unwrap_or_else(|| "legalName".to_owned())),
        order_dir: Some(query.order_dir.unwrap_or_else(|| "asc".to_owned())),
        action: query.action,
    };
    let use_case = ListCustomersUseCase::new(PostgresCustomerRepository::new());
    let response = use_case.execute(command).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn picker(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<PickerCustomersQuery>,
) -> laravel::Result<Json<PageResponse<CustomerListResponse>>> {
    let command = ListCustomersCommand {
        search: query.search,
        rif: None,
        kind: query.kind,
        active: Some(true),
        portal_access: None,
        has_active_warehouse: Some(true),
        page: query.page.unwrap_or(0),
        size: query.size.unwrap_or(10),
        order_by: Some("legalName".to_owned()),
        order_dir: Some("asc".to_owned()),
        action: None,
    };
    let use_case = ListCustomersUseCase::new(PostgresCustomerRepository::new());
    let response = use_case.execute(command).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<CustomerDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = GetCustomerUseCase::new(PostgresCustomerRepository::new());
    let response = use_case.execute(id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn update(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdateCustomerRequest>,
) -> laravel::Result<Json<CustomerDetailResponse>> {
    let id = parse_id(id)?;
    let current_active: Option<bool> = laravel::db::query!("SELECT active FROM customers WHERE id = {id}")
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
    let use_case = UpdateCustomerUseCase::new(PostgresCustomerRepository::new());
    let response = use_case.execute(id, request).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn change_portal_password(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<ChangeCustomerPortalPasswordRequest>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = ChangeCustomerPortalPasswordUseCase::new(PostgresCustomerRepository::new());
    use_case.execute(id, request).await.map_err(to_http)?;
    Ok(NoContent)
}

pub async fn delete(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = DeleteCustomerUseCase::new(PostgresCustomerRepository::new());
    use_case.execute(id).await.map_err(to_http)?;
    Ok(NoContent)
}
