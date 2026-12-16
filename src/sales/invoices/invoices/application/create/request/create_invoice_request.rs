use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CreateInvoiceRequest {
    pub order_id: Option<Uuid>,
    pub order_ids: Option<Vec<Uuid>>,
    pub quote_ids: Option<Vec<Uuid>>,
    pub customer_id: Option<Uuid>,
    pub created_by: Option<Uuid>,
    pub payment_type: Option<String>,
    pub notes: Option<String>,
    pub use_balance: Option<bool>,
    pub balance_amount: Option<f64>,
    pub payment_method_id: Option<Uuid>,
    pub confirmation_password: Option<String>,
    pub lines: Option<Vec<InvoiceLineRequest>>,
    pub issue_date: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceLineRequest {
    pub product_id: Option<Uuid>,
    pub quantity: Option<f64>,
    pub unit_price: Option<f64>,
    pub warehouse_allocations: Option<Vec<WarehouseAllocationRequest>>,
}

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct WarehouseAllocationRequest {
    pub warehouse_id: Option<Uuid>,
    pub allocated: Option<f64>,
}
