use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReturnResponse {
    pub id: Uuid,
    pub return_number: String,
    pub invoice_id: Uuid,
    pub invoice_number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub customer_rif: String,
    pub return_type: String,
    pub reason: String,
    pub total: f64,
    pub created_by: Uuid,
    pub created_by_name: String,
    pub created_at: String,
    pub updated_at: String,
    pub status: String,
    pub cancelled_reason: Option<String>,
    pub cancelled_at: Option<String>,
    pub cancelled_by: Option<Uuid>,
    pub lines: Vec<ReturnLineResponse>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReturnLineResponse {
    pub product_id: Uuid,
    pub quantity: f64,
    pub unit_price: f64,
    pub subtotal: f64,
    pub allocations: Vec<AllocationResponse>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllocationResponse {
    pub warehouse_id: Uuid,
    pub warehouse_name: String,
    pub allocated: f64,
}
