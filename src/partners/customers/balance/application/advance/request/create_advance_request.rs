use laravel::numeric::Decimal;
use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CreateAdvanceRequest {
    pub amount: Option<Decimal>,
    pub payment_method_id: Option<Uuid>,
    pub notes: Option<String>,
}
