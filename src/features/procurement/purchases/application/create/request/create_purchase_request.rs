use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CreatePurchaseRequest {
    pub supplier_id: Option<Uuid>,
    pub warehouse_id: Option<Uuid>,
    pub payment_type: Option<String>,
    pub issue_date: Option<String>,
    pub due_date: Option<String>,
    pub notes: Option<String>,
    pub lines: Option<Vec<LineRequest>>,
}

#[laravel::input]
#[validate(anyone)]
#[derive(Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LineRequest {
    pub product_id: Option<Uuid>,
    pub quantity: Option<f64>,
    pub unit_cost: Option<f64>,
    pub warehouse_allocations: Option<Vec<AllocationRequest>>,
}

#[laravel::input]
#[validate(anyone)]
#[derive(Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AllocationRequest {
    pub warehouse_id: Option<Uuid>,
    pub quantity: Option<f64>,
}
