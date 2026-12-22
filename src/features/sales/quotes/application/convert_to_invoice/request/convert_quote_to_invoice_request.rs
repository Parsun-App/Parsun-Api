use crate::features::portal::application::dto::request::PaymentSplitRequest;
use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct ConvertQuoteToInvoiceRequest {
    pub payment_type: Option<String>,
    pub confirmation_password: Option<String>,
    pub use_balance: Option<bool>,
    pub balance_amount: Option<f64>,
    pub payment_method_id: Option<Uuid>,
    pub payment_splits: Option<Vec<PaymentSplitRequest>>,
    pub issue_date: Option<String>,
}
