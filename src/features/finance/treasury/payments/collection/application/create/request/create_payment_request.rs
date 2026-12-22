use laravel::http::UploadedFile;

use crate::features::portal::application::dto::request::PaymentSplitRequest;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[derive(Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PaymentTargetRequest {
    pub invoice_id: Option<Uuid>,
    pub amount: Option<Decimal>,
}

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CreatePaymentRequest {
    pub customer_id: Option<Uuid>,
    #[serde(alias = "paymentStatus")]
    pub status: Option<String>,
    pub amount: Option<Decimal>,
    pub balance_amount: Option<Decimal>,
    pub payment_method_id: Option<Uuid>,
    pub reference_number: Option<String>,
    pub payment_date: Option<String>,
    pub notes: Option<String>,
    pub target_invoice_id: Option<Uuid>,
    pub targets: Option<Vec<PaymentTargetRequest>>,
    pub voucher_path: Option<String>,
    pub justificante: Option<UploadedFile>,
    pub justificantes: Option<Vec<UploadedFile>>,
    pub payment_splits: Option<Vec<PaymentSplitRequest>>,
}
