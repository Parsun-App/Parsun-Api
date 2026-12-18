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
pub use crate::features::partners::customers::profile::application::dto::query::customer_queries::{ListCustomersQuery, PickerCustomersQuery};
use super::customer_controller_helpers::*;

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
    let use_case = UpdateCustomerUseCase::new(PostgresCustomerRepository::new());
    let response = use_case
        .execute_with_actor(id, request, Some(user.id))
        .await
        .map_err(to_http)?;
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
