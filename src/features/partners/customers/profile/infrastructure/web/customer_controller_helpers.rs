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

pub(crate) fn to_http(error: CustomerError) -> laravel::Error {
    let status = match &error {
        CustomerError::NotFound(_) => 404,
        CustomerError::DuplicateRif(_) => 409,
        CustomerError::HasAssociatedRecords(_) => 409,
        CustomerError::WarehouseNotFound(_) => 404,
        CustomerError::Validation(_) => 400,
        CustomerError::Forbidden(_) => 403,
        CustomerError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            CustomerError::Validation(format!("Invalid Customer ID format: {raw}")),
        )
    })
}
