use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::dto::response::stock_overview_response::StockOverviewResponse;
use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::queries::model::stock_overview_filter::StockOverviewFilter;
use crate::features::inventory::warehouses::stock::application::queries::model::stock_overview_group_by::StockOverviewGroupBy;
use crate::features::inventory::warehouses::stock::application::queries::use_case::get_stock_overview_use_case::GetStockOverviewUseCase;
use crate::features::inventory::warehouses::stock::infrastructure::persistence::queries::postgres_stock_overview_query_adapter::PostgresStockOverviewQueryAdapter;
use crate::features::inventory::warehouses::stock::infrastructure::web::warehouse_stock_controller::to_http;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct StockOverviewQuery {
    pub warehouse_id: Option<String>,
    pub category_id: Option<String>,
    pub search: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub group_by: Option<String>,
}

pub async fn get_stock(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<StockOverviewQuery>,
) -> laravel::Result<Json<StockOverviewResponse>> {
    let warehouse_id = parse_optional_uuid(query.warehouse_id, "warehouseId")?;
    let category_id = parse_optional_uuid(query.category_id, "categoryId")?;
    let group_by = match query.group_by.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => StockOverviewGroupBy::parse(value).ok_or_else(|| {
            crate::shared::infrastructure::i18n::http_error(400, StockError::Validation(format!("Invalid grouping: {value}")))
        })?,
        None => StockOverviewGroupBy::None,
    };
    let filter = StockOverviewFilter::new(
        warehouse_id,
        category_id,
        query.search,
        query.page.unwrap_or(0),
        query.size.unwrap_or(10),
        group_by,
    )
    .map_err(to_http)?;
    let use_case = GetStockOverviewUseCase::new(PostgresStockOverviewQueryAdapter::new());
    let response = use_case.execute(filter).await.map_err(to_http)?;
    Ok(Json(response))
}

fn parse_optional_uuid(raw: Option<String>, parameter: &str) -> laravel::Result<Option<Uuid>> {
    match raw {
        Some(value) if !value.trim().is_empty() => Uuid::parse_str(value.trim()).map(Some).map_err(|_| {
            crate::shared::infrastructure::i18n::http_error(
                400,
                StockError::Validation(format!(
                    "Invalid value '{value}' for parameter '{parameter}'. Expected a valid UUID."
                )),
            )
        }),
        _ => Ok(None),
    }
}
