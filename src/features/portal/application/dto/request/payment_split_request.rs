use laravel::numeric::Decimal;
use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
#[derive(Debug, Clone)]
pub struct PaymentSplitRequest {
    pub payment_method_id: Option<Uuid>,
    pub amount: Option<Decimal>,
    pub reference_number: Option<String>,
    pub voucher_index: Option<i32>,
}
