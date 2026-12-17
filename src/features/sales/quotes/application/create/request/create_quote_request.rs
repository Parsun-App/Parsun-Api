use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CreateQuoteRequest {
    pub customer_id: Option<Uuid>,
    pub expiry_date: Option<String>,
    pub notes: Option<String>,
    pub lines: Option<Vec<QuoteLineRequest>>,
}

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct QuoteLineRequest {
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
    pub allocated_quantity: Option<f64>,
}
