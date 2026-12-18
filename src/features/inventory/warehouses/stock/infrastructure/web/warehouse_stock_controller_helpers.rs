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
pub use crate::features::inventory::warehouses::stock::application::dto::query::warehouse_stock_query::{WarehouseStockQuery};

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
