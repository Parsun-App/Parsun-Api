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

fn to_http(error: WarehouseAccessError) -> laravel::Error {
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

fn parse_uuid(raw: &str) -> laravel::Result<Uuid> {
    Uuid::parse_str(raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            WarehouseAccessError::Validation(format!("Invalid UUID: {raw}")),
        )
    })
}

pub async fn list_warehouses(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(customer_id): Params<String>,
) -> laravel::Result<Json<Vec<CustomerWarehouseAccessResponse>>> {
    let customer_id = parse_uuid(&customer_id)?;
    let use_case = ListCustomerWarehousesUseCase::new(
        PostgresCustomerWarehouseAccessRepository::new(),
        PostgresCustomerRepository::new(),
    );
    let response = use_case.execute(customer_id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn grant_access(
    Authenticated(user): Authenticated<JwtUser>,
    Params((customer_id, warehouse_id)): Params<(String, String)>,
) -> laravel::Result<Created<CustomerWarehouseAccessResponse>> {
    let customer_id = parse_uuid(&customer_id)?;
    let warehouse_id = parse_uuid(&warehouse_id)?;
    let use_case = GrantWarehouseAccessUseCase::new(
        PostgresCustomerWarehouseAccessRepository::new(),
        PostgresCustomerRepository::new(),
    );
    let response = use_case
        .execute(customer_id, warehouse_id, user.id)
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub async fn revoke_access(
    Authenticated(_user): Authenticated<JwtUser>,
    Params((customer_id, warehouse_id)): Params<(String, String)>,
) -> laravel::Result<NoContent> {
    let customer_id = parse_uuid(&customer_id)?;
    let warehouse_id = parse_uuid(&warehouse_id)?;
    let use_case = RevokeWarehouseAccessUseCase::new(PostgresCustomerWarehouseAccessRepository::new());
    use_case
        .execute(customer_id, warehouse_id)
        .await
        .map_err(to_http)?;
    Ok(NoContent)
}
