use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
pub struct CompanyLogoUpload {
    pub file: Option<UploadedFile>,
}

#[laravel::input]
#[validate(anyone)]
pub struct CompanyPreviewForm {
    pub file: Option<UploadedFile>,
    #[serde(rename = "companyLogo")]
    pub company_logo: Option<UploadedFile>,
    #[serde(rename = "removePdfLogo")]
    #[serde(default)]
    pub remove_pdf_logo: bool,
    #[serde(rename = "removeLogo")]
    #[serde(default)]
    pub remove_logo: bool,
}
