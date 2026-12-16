use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CreateReturnRequest {
    pub invoice_id: Option<Uuid>,
    pub customer_id: Option<Uuid>,
    pub return_type: Option<String>,
    pub reason: Option<String>,
    pub lines: Option<Vec<ReturnLineRequest>>,
}

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct ReturnLineRequest {
    pub invoice_line_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub quantity: Option<f64>,
    pub unit_price: Option<f64>,
    pub subtotal: Option<f64>,
    pub reason: Option<String>,
    pub allocations: Option<Vec<AllocationRequest>>,
}

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct AllocationRequest {
    pub warehouse_id: Option<Uuid>,
    pub allocated: Option<f64>,
}
