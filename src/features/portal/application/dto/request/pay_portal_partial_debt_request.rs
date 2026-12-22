use laravel::numeric::Decimal;
use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct PayPortalPartialDebtRequest {
    pub payment_method_id: Option<Uuid>,
    pub reference_number: Option<String>,
    pub payment_date: Option<String>,
    pub amount: Option<Decimal>,
    pub use_balance: Option<bool>,
    pub balance_amount: Option<Decimal>,
    pub payment_splits: Option<Vec<super::payment_split_request::PaymentSplitRequest>>,
}
