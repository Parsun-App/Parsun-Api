use laravel::http::UploadedFile;

use crate::features::portal::application::dto::request::PaymentSplitRequest;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct PayCustomerDebtRequest {
    pub payment_method_id: Option<Uuid>,
    pub reference_number: Option<String>,
    pub payment_date: Option<String>,
    pub amount: Option<Decimal>,
    pub use_balance: Option<bool>,
    pub balance_amount: Option<Decimal>,
    pub notes: Option<String>,
    pub justificante: Option<UploadedFile>,
    pub justificantes: Option<Vec<UploadedFile>>,
    pub payment_splits: Option<Vec<PaymentSplitRequest>>,
}
