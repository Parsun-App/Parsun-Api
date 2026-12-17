use serde::Serialize;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::dto::response::stock_overview_group::StockOverviewGroup;
use crate::features::inventory::warehouses::stock::application::dto::response::stock_overview_item::StockOverviewItem;
use crate::features::inventory::warehouses::stock::application::queries::model::stock_overview_group_by::StockOverviewGroupBy;
use crate::shared::dto::PageResponse;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockOverviewResponse {
    pub stock: Option<PageResponse<StockOverviewItem>>,
    pub summary: StockOverviewSummary,
    pub warehouses: Vec<StockOverviewOption>,
    pub categories: Vec<StockOverviewOption>,
    pub group_by: StockOverviewGroupBy,
    pub groups: Option<PageResponse<StockOverviewGroup>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockOverviewSummary {
    pub product_count: i64,
    pub warehouse_count: i64,
    pub total_quantity: f64,
    pub reserved_quantity: f64,
    pub available_quantity: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockOverviewOption {
    pub id: Uuid,
    pub name: String,
}
