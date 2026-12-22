use laravel::http::UploadedFile;
use laravel::prelude::*;

#[laravel::input]
#[validate(anyone)]
pub struct PayPortalInvoiceUpload {
    pub request: UploadedFile,
    pub justificante: Option<UploadedFile>,
    pub justificantes: Option<Vec<UploadedFile>>,
}

#[laravel::input]
#[validate(anyone)]
pub struct PayPortalDebtUpload {
    pub request: UploadedFile,
    pub justificante: Option<UploadedFile>,
    pub justificantes: Option<Vec<UploadedFile>>,
}

#[laravel::input]
#[validate(anyone)]
pub struct PayPortalPartialDebtUpload {
    pub request: UploadedFile,
    pub justificante: Option<UploadedFile>,
    pub justificantes: Option<Vec<UploadedFile>>,
}

#[laravel::input]
#[validate(anyone)]
pub struct RegisterPortalPaymentUpload {
    pub request: UploadedFile,
    pub justificante: Option<UploadedFile>,
    pub justificantes: Option<Vec<UploadedFile>>,
}

#[laravel::input]
#[validate(anyone)]
pub struct PayPortalOrderUpload {
    pub request: UploadedFile,
    pub justificante: Option<UploadedFile>,
    pub justificantes: Option<Vec<UploadedFile>>,
}
