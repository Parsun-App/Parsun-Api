use laravel::numeric::Decimal;
use laravel::http::UploadedFile;
use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CreateAdvanceRequest {
    pub amount: Option<Decimal>,
    pub payment_method_id: Option<Uuid>,
    pub notes: Option<String>,
    pub payment_date: Option<String>,
    pub reference_number: Option<String>,
    pub payment_splits: Option<Vec<crate::features::portal::application::dto::request::PaymentSplitRequest>>,
}

#[laravel::input]
#[validate(anyone)]
pub struct CreateAdvanceUpload {
    pub request: UploadedFile,
    pub justificantes: Option<Vec<UploadedFile>>,
}
