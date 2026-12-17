use serde::Serialize;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::movements::model::stock_movement_group_by::StockMovementGroupBy;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movement_group::StockMovementGroup;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movement_response::StockMovementResponse;
use crate::shared::dto::PageResponse;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockMovementsResponse {
    pub summary: StockMovementsSummary,
    pub warehouses: Vec<StockMovementsWarehouseOption>,
    pub products: Vec<StockMovementsProductOption>,
    pub group_by: StockMovementGroupBy,
    pub movements: Option<PageResponse<StockMovementResponse>>,
    pub groups: Option<PageResponse<StockMovementGroup>>,
}

impl StockMovementsResponse {
    pub fn ungrouped(
        summary: StockMovementsSummary,
        warehouses: Vec<StockMovementsWarehouseOption>,
        products: Vec<StockMovementsProductOption>,
        movements: PageResponse<StockMovementResponse>,
    ) -> Self {
        Self {
            summary,
            warehouses,
            products,
            group_by: StockMovementGroupBy::None,
            movements: Some(movements),
            groups: None,
        }
    }

    pub fn grouped(
        summary: StockMovementsSummary,
        warehouses: Vec<StockMovementsWarehouseOption>,
        products: Vec<StockMovementsProductOption>,
        group_by: StockMovementGroupBy,
        groups: PageResponse<StockMovementGroup>,
    ) -> Self {
        Self {
            summary,
            warehouses,
            products,
            group_by,
            movements: None,
            groups: Some(groups),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockMovementsSummary {
    pub movement_count: i64,
    pub product_count: i64,
    pub warehouse_count: i64,
    pub entry_quantity: f64,
    pub exit_quantity: f64,
    pub net_quantity: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockMovementsWarehouseOption {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockMovementsProductOption {
    pub id: Uuid,
    pub name: String,
    pub code: String,
}
