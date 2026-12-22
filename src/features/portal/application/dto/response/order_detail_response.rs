use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderDetailResponse {
    pub id: Uuid,
    pub order_number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub customer_rif: String,
    pub created_by: Option<Uuid>,
    pub created_by_name: Option<String>,
    pub status: String,
    pub notes: Option<String>,
    pub subtotal: f64,
    pub invoice_id: Option<Uuid>,
    pub invoice_number: Option<String>,
    pub cancelled_at: Option<String>,
    pub cancelled_reason: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub lines: Vec<OrderLineDetailResponse>,
    pub credit_limit: Option<f64>,
    pub available_credit: Option<f64>,
    pub balance_in_favor: Option<f64>,
    pub current_debt: Option<f64>,
    pub pending_orders_amount: Option<f64>,
    pub attached_payment_amount: Option<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderLineDetailResponse {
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
    pub warehouse_allocations: Vec<AllocationDetail>,
    pub warehouse_stocks: Vec<WarehouseStockDetail>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllocationDetail {
    pub warehouse_id: Uuid,
    pub warehouse_code: Option<String>,
    pub warehouse_name: Option<String>,
    pub allocated: f64,
    pub available_stock: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WarehouseStockDetail {
    pub warehouse_id: Uuid,
    pub warehouse_code: Option<String>,
    pub warehouse_name: Option<String>,
    pub quantity: f64,
    pub reserved: f64,
    pub available: f64,
}
