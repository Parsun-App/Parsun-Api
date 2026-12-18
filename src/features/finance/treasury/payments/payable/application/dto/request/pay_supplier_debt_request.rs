use laravel::http::UploadedFile;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct PaySupplierDebtRequest {
    pub payment_method_id: Option<Uuid>,
    pub amount: Option<Decimal>,
    pub reference_number: Option<String>,
    pub payment_date: Option<String>,
    pub notes: Option<String>,
    pub justificante: Option<UploadedFile>,
}
