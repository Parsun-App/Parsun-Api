use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CreateOrderRequest {
    pub customer_id: Option<Uuid>,
    pub notes: Option<String>,
    pub lines: Option<Vec<OrderLineRequest>>,
}

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct OrderLineRequest {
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
