use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInvoiceRequest {
    pub payment_type: Option<String>,
    pub notes: Option<String>,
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
