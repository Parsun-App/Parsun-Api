use laravel::auth::Authenticated;
use laravel::http::{Created, Json};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::inventory::warehouses::management::infrastructure::persistence::adapters::postgres_warehouse_repository::PostgresWarehouseRepository;
use crate::features::inventory::warehouses::stock::application::adjustment::request::stock_adjustment_request::StockAdjustmentRequest;
use crate::features::inventory::warehouses::stock::application::adjustment::use_case::stock_adjustment_use_case::StockAdjustmentUseCase;
use crate::features::inventory::warehouses::stock::application::dto::response::warehouse_stock_response::WarehouseStockResponse;
use crate::features::inventory::warehouses::stock::application::entry::request::stock_entry_request::StockEntryRequest;
use crate::features::inventory::warehouses::stock::application::entry::use_case::stock_entry_use_case::StockEntryUseCase;
use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::exit::request::stock_exit_request::StockExitRequest;
use crate::features::inventory::warehouses::stock::application::exit::use_case::stock_exit_use_case::StockExitUseCase;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movement_response::StockMovementResponse;
use crate::features::inventory::warehouses::stock::application::queries::use_case::get_warehouse_stock_use_case::GetWarehouseStockUseCase;
use crate::features::inventory::warehouses::stock::application::transfer::request::transfer_stock_request::TransferStockRequest;
use crate::features::inventory::warehouses::stock::application::transfer::use_case::transfer_stock_use_case::TransferStockUseCase;
use crate::features::inventory::warehouses::stock::infrastructure::integration::local_stock_catalog_gateway_adapter::LocalStockCatalogGatewayAdapter;
use crate::features::inventory::warehouses::stock::infrastructure::persistence::adapters::postgres_stock_movement_repository::PostgresStockMovementRepository;
use crate::features::inventory::warehouses::stock::infrastructure::persistence::adapters::postgres_warehouse_stock_repository::PostgresWarehouseStockRepository;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct WarehouseStockQuery {
    pub page: Option<i64>,
    pub size: Option<i64>,
}

pub(crate) fn to_http(error: StockError) -> laravel::Error {
    let status = match &error {
        StockError::ProductNotFound(_) => 404,
        StockError::WarehouseNotFound(_) => 404,
        StockError::WarehouseNotActive(_) => 422,
        StockError::InsufficientStock { .. } => 409,
        StockError::ProductNotInWarehouse { .. } => 404,
        StockError::Validation(_) => 400,
        StockError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_uuid(raw: String, field: &str) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            StockError::Validation(format!("Invalid {field} id: {raw}")),
        )
    })
}

pub async fn get_stock(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(warehouse_id): Params<String>,
    Query(query): Query<WarehouseStockQuery>,
) -> laravel::Result<Json<PageResponse<WarehouseStockResponse>>> {
    let warehouse_id = parse_uuid(warehouse_id, "warehouse")?;
    let use_case = GetWarehouseStockUseCase::new(
        PostgresWarehouseRepository::new(),
        PostgresWarehouseStockRepository::new(),
    );
    let response = use_case
        .execute(warehouse_id, query.page.unwrap_or(0), query.size.unwrap_or(20))
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn entry(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(warehouse_id): Params<String>,
    Json(request): Json<StockEntryRequest>,
) -> laravel::Result<Created<Vec<StockMovementResponse>>> {
    let warehouse_id = parse_uuid(warehouse_id, "warehouse")?;
    let use_case = StockEntryUseCase::new(
        PostgresWarehouseRepository::new(),
        PostgresWarehouseStockRepository::new(),
        PostgresStockMovementRepository::new(),
        LocalStockCatalogGatewayAdapter::new(),
    );
    let response = use_case.execute(warehouse_id, request).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn exit(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(warehouse_id): Params<String>,
    Json(request): Json<StockExitRequest>,
) -> laravel::Result<Created<Vec<StockMovementResponse>>> {
    let warehouse_id = parse_uuid(warehouse_id, "warehouse")?;
    let use_case = StockExitUseCase::new(
        PostgresWarehouseRepository::new(),
        PostgresWarehouseStockRepository::new(),
        PostgresStockMovementRepository::new(),
        LocalStockCatalogGatewayAdapter::new(),
    );
    let response = use_case.execute(warehouse_id, request).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn adjustment(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(warehouse_id): Params<String>,
    Json(request): Json<StockAdjustmentRequest>,
) -> laravel::Result<Created<StockMovementResponse>> {
    let warehouse_id = parse_uuid(warehouse_id, "warehouse")?;
    let use_case = StockAdjustmentUseCase::new(
        PostgresWarehouseRepository::new(),
        PostgresWarehouseStockRepository::new(),
        PostgresStockMovementRepository::new(),
        LocalStockCatalogGatewayAdapter::new(),
    );
    let response = use_case.execute(warehouse_id, request).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn transfer(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(warehouse_id): Params<String>,
    Json(request): Json<TransferStockRequest>,
) -> laravel::Result<Created<Vec<StockMovementResponse>>> {
    let warehouse_id = parse_uuid(warehouse_id, "warehouse")?;
    let use_case = TransferStockUseCase::new(
        PostgresWarehouseRepository::new(),
        PostgresWarehouseStockRepository::new(),
        PostgresStockMovementRepository::new(),
        LocalStockCatalogGatewayAdapter::new(),
    );
    let response = use_case.execute(warehouse_id, request).await.map_err(to_http)?;
    Ok(Created(response))
}
