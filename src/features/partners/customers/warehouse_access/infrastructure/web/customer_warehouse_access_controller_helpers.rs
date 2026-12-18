use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;
use crate::features::partners::customers::warehouse_access::application::dto::response::customer_warehouse_access_response::CustomerWarehouseAccessResponse;
use crate::features::partners::customers::warehouse_access::application::exceptions::customer_warehouse_access_not_found_exception::WarehouseAccessError;
use crate::features::partners::customers::warehouse_access::application::grant::use_case::grant_warehouse_access_use_case::GrantWarehouseAccessUseCase;
use crate::features::partners::customers::warehouse_access::application::list::use_case::list_customer_warehouses_use_case::ListCustomerWarehousesUseCase;
use crate::features::partners::customers::warehouse_access::application::revoke::use_case::revoke_warehouse_access_use_case::RevokeWarehouseAccessUseCase;
use crate::features::partners::customers::warehouse_access::infrastructure::persistence::adapters::postgres_customer_warehouse_access_repository::PostgresCustomerWarehouseAccessRepository;
use crate::features::partners::customers::profile::infrastructure::persistence::adapters::postgres_customer_repository::PostgresCustomerRepository;
use crate::shared::infrastructure::security::JwtUser;

pub(crate) fn to_http(error: WarehouseAccessError) -> laravel::Error {
    let status = match &error {
        WarehouseAccessError::NotFound(_, _) => 404,
        WarehouseAccessError::AlreadyExists(_, _) => 409,
        WarehouseAccessError::CustomerNotFound(_) => 404,
        WarehouseAccessError::WarehouseNotFound(_) => 404,
        WarehouseAccessError::Validation(_) => 400,
        WarehouseAccessError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_uuid(raw: &str) -> laravel::Result<Uuid> {
    Uuid::parse_str(raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            WarehouseAccessError::Validation(format!("Invalid UUID: {raw}")),
        )
    })
}
