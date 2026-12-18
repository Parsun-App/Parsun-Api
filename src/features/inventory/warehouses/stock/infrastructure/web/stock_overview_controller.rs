use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;

use crate::features::inventory::warehouses::stock::application::dto::response::stock_overview_response::StockOverviewResponse;
use crate::features::inventory::warehouses::stock::application::queries::use_case::get_stock_overview_use_case::GetStockOverviewUseCase;
use crate::features::inventory::warehouses::stock::infrastructure::persistence::queries::postgres_stock_overview_query_adapter::PostgresStockOverviewQueryAdapter;
use crate::features::inventory::warehouses::stock::infrastructure::web::stock_overview_query::StockOverviewQuery;
use crate::features::inventory::warehouses::stock::infrastructure::web::warehouse_stock_controller::to_http;
use crate::shared::infrastructure::security::JwtUser;

pub async fn get_stock(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<StockOverviewQuery>,
) -> laravel::Result<Json<StockOverviewResponse>> {
    let filter = query.to_filter().map_err(to_http)?;
    let use_case = GetStockOverviewUseCase::new(PostgresStockOverviewQueryAdapter::new());
    let response = use_case.execute(filter).await.map_err(to_http)?;
    Ok(Json(response))
}
