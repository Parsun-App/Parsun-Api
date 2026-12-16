use laravel::numeric::Decimal;
use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[derive(Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PortalOrderLineRequest {
    pub product_id: Option<Uuid>,
    pub quantity: Option<Decimal>,
    pub unit_price: Option<Decimal>,
}

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CreatePortalOrderRequest {
    pub notes: Option<String>,
    pub lines: Option<Vec<PortalOrderLineRequest>>,
}
