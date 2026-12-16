use serde::Serialize;
use uuid::Uuid;

use super::quote_allocation_detail_response::QuoteAllocationDetailResponse;
use super::warehouse_stock_info_response::WarehouseStockInfoResponse;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuoteLineDetailResponse {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub product_code: String,
    pub quantity: f64,
    pub unit_price: f64,
    pub line_total: f64,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
    pub base_quantity: f64,
    pub allocations: Vec<QuoteAllocationDetailResponse>,
    pub warehouse_stocks: Vec<WarehouseStockInfoResponse>,
}
