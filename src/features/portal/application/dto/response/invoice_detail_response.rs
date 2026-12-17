use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceDetailResponse {
    pub id: Uuid,
    pub invoice_number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub customer_rif: String,
    pub created_by: Option<Uuid>,
    pub created_by_name: Option<String>,
    pub order_id: Option<Uuid>,
    pub order_number: Option<String>,
    pub status: String,
    pub status_label: String,
    pub payment_type: String,
    pub notes: Option<String>,
    pub subtotal: f64,
    pub credit_applied: f64,
    pub debit_applied: f64,
    pub total: f64,
    pub notes_list: Vec<NoteInfo>,
    pub cancelled_at: Option<String>,
    pub cancelled_reason: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub issue_date: Option<String>,
    pub due_date: Option<String>,
    pub lines: Vec<InvoiceLineDetailResponse>,
    pub returned_total: f64,
    pub return_status: Option<String>,
    pub returns: Vec<ReturnDetail>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteInfo {
    pub id: Uuid,
    pub note_number: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub amount: f64,
    pub reason: String,
    pub application_date: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceLineDetailResponse {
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
    pub warehouse_allocations: Vec<WarehouseAllocationResponse>,
    pub warehouse_stocks: Vec<WarehouseStockDetail>,
    pub returned_quantity: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WarehouseAllocationResponse {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub warehouse_code: Option<String>,
    pub warehouse_name: Option<String>,
    pub available: f64,
    pub allocated: f64,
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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReturnDetail {
    pub id: Uuid,
    pub return_number: String,
    pub return_type: String,
    pub reason: String,
    pub total: f64,
    pub created_at: Option<String>,
    pub created_by_name: Option<String>,
    pub lines: Vec<ReturnLineDetail>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReturnLineDetail {
    pub product_id: Uuid,
    pub product_name: String,
    pub product_code: String,
    pub quantity: f64,
    pub unit_price: f64,
    pub subtotal: f64,
    pub allocations: Vec<ReturnLineAllocationDetail>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReturnLineAllocationDetail {
    pub warehouse_id: Uuid,
    pub warehouse_name: String,
    pub allocated: f64,
}
