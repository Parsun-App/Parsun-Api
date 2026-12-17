use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseDetailResponse {
    pub id: Uuid,
    pub purchase_number: String,
    pub supplier_id: Uuid,
    pub supplier_name: String,
    pub supplier_rif: String,
    pub created_by: Uuid,
    pub created_by_name: String,
    pub status: String,
    pub payment_type: String,
    pub issue_date: String,
    pub due_date: String,
    pub notes: Option<String>,
    pub subtotal: f64,
    pub returned_total: f64,
    pub total_paid: f64,
    pub balance: f64,
    pub confirmed_at: Option<String>,
    pub cancelled_at: Option<String>,
    pub cancelled_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub lines: Vec<LineDetailResponse>,
    pub returns: Vec<PurchaseReturnDetailResponse>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LineDetailResponse {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub product_code: String,
    pub quantity: f64,
    pub unit_cost: f64,
    pub subtotal: f64,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
    pub base_quantity: f64,
    pub returned_quantity: f64,
    pub allocations: Vec<AllocationDetail>,
    pub stock_items: Vec<StockItemDetail>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllocationDetail {
    pub warehouse_id: Uuid,
    pub warehouse_code: String,
    pub warehouse_name: String,
    pub allocated_quantity: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockItemDetail {
    pub warehouse_id: Uuid,
    pub warehouse_code: String,
    pub warehouse_name: String,
    pub quantity: f64,
    pub reserved: f64,
    pub available: f64,
}


#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseReturnDetailResponse {
    pub id: Uuid,
    pub return_number: String,
    pub return_type: String,
    pub reason: String,
    pub total: f64,
    pub created_by: Uuid,
    pub created_by_name: String,
    pub created_at: String,
    pub lines: Vec<PurchaseReturnLineDetailResponse>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseReturnLineDetailResponse {
    pub purchase_line_id: Uuid,
    pub product_id: Uuid,
    pub quantity: f64,
    pub unit_cost: f64,
    pub subtotal: f64,
    pub allocations: Vec<PurchaseReturnAllocationDetailResponse>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseReturnAllocationDetailResponse {
    pub warehouse_id: Uuid,
    pub allocated: f64,
}
