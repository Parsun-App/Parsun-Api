use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::inventory::warehouses::management::infrastructure::persistence::adapters::postgres_warehouse_repository::PostgresWarehouseRepository;
use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movement_response::StockMovementResponse;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movements_response::StockMovementsResponse;
use crate::features::inventory::warehouses::stock::application::movements::use_case::get_stock_movements_use_case::GetStockMovementsUseCase;
use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use crate::features::inventory::warehouses::stock::infrastructure::integration::local_stock_catalog_gateway_adapter::LocalStockCatalogGatewayAdapter;
use crate::features::inventory::warehouses::stock::infrastructure::persistence::adapters::postgres_stock_movement_repository::PostgresStockMovementRepository;
use crate::features::inventory::warehouses::stock::infrastructure::persistence::queries::postgres_stock_movement_query_adapter::PostgresStockMovementQueryAdapter;
use crate::features::inventory::warehouses::stock::infrastructure::web::stock_movements_query::StockMovementsQuery;
use crate::features::inventory::warehouses::stock::infrastructure::web::warehouse_stock_controller::{parse_uuid, to_http};
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct WarehouseMovementsQuery {
    pub product_id: Option<String>,
    pub movement_type: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
}

pub async fn get_global_movements(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<StockMovementsQuery>,
) -> laravel::Result<Json<StockMovementsResponse>> {
    let filter = query.to_filter().map_err(to_http)?;
    let use_case = GetStockMovementsUseCase::new(
        PostgresWarehouseRepository::new(),
        PostgresStockMovementRepository::new(),
        LocalStockCatalogGatewayAdapter::new(),
        PostgresStockMovementQueryAdapter::new(),
    );
    let response = use_case.execute_filter(filter).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get_movements(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(warehouse_id): Params<String>,
    Query(query): Query<WarehouseMovementsQuery>,
) -> laravel::Result<Json<PageResponse<StockMovementResponse>>> {
    let warehouse_id = parse_uuid(warehouse_id, "warehouse")?;
    let product_id = match query.product_id {
        Some(raw) if !raw.trim().is_empty() => Some(Uuid::parse_str(raw.trim()).map_err(|_| {
            crate::shared::infrastructure::i18n::http_error(400, StockError::Validation(format!("Invalid product id: {raw}")))
        })?),
        _ => None,
    };
    let movement_type = match query.movement_type {
        Some(raw) if !raw.trim().is_empty() => Some(MovementType::parse(&raw).ok_or_else(|| {
            crate::shared::infrastructure::i18n::http_error(400, StockError::Validation(format!("Invalid movement type: {raw}")))
        })?),
        _ => None,
    };
    let use_case = GetStockMovementsUseCase::new(
        PostgresWarehouseRepository::new(),
        PostgresStockMovementRepository::new(),
        LocalStockCatalogGatewayAdapter::new(),
        PostgresStockMovementQueryAdapter::new(),
    );
    let response = use_case
        .execute(
            warehouse_id,
            product_id,
            movement_type,
            query.page.unwrap_or(0),
            query.size.unwrap_or(20),
        )
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}
