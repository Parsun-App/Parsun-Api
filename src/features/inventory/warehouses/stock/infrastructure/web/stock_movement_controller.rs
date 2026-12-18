use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;

use crate::features::inventory::warehouses::management::infrastructure::persistence::adapters::postgres_warehouse_repository::PostgresWarehouseRepository;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movement_response::StockMovementResponse;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movements_response::StockMovementsResponse;
use crate::features::inventory::warehouses::stock::application::movements::use_case::get_stock_movements_use_case::GetStockMovementsUseCase;
use crate::features::inventory::warehouses::stock::infrastructure::integration::local_stock_catalog_gateway_adapter::LocalStockCatalogGatewayAdapter;
use crate::features::inventory::warehouses::stock::infrastructure::persistence::adapters::postgres_stock_movement_repository::PostgresStockMovementRepository;
use crate::features::inventory::warehouses::stock::infrastructure::persistence::queries::postgres_stock_movement_query_adapter::PostgresStockMovementQueryAdapter;
use crate::features::inventory::warehouses::stock::infrastructure::web::stock_movements_query::{StockMovementsQuery, WarehouseMovementsQuery};
use crate::features::inventory::warehouses::stock::infrastructure::web::warehouse_stock_controller::to_http;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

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
    let params = query.to_params(warehouse_id).map_err(to_http)?;
    let use_case = GetStockMovementsUseCase::new(
        PostgresWarehouseRepository::new(),
        PostgresStockMovementRepository::new(),
        LocalStockCatalogGatewayAdapter::new(),
        PostgresStockMovementQueryAdapter::new(),
    );
    let response = use_case
        .execute(
            params.warehouse_id,
            params.product_id,
            params.movement_type,
            params.page,
            params.size,
        )
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}
