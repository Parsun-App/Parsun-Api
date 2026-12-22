use laravel::numeric::Decimal;
use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct RegisterPortalPaymentRequest {
    pub invoice_id: Option<Uuid>,
    pub amount: Option<Decimal>,
    pub payment_method_id: Option<Uuid>,
    pub payment_date: Option<String>,
    pub reference_number: Option<String>,
    pub notes: Option<String>,
    pub payment_splits: Option<Vec<super::payment_split_request::PaymentSplitRequest>>,
}
