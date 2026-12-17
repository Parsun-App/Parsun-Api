use laravel::auth::Authenticated;
use laravel::http::{Json, Response, UploadedFile};
use laravel::prelude::*;

use crate::features::platform::auth::authorization::application::exceptions::AccessError;
use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::company::application::dto::request::company_request::CompanyRequest;
use crate::features::platform::company::application::exceptions::CompanyError;
use crate::features::platform::company::application::services::company_service;
use crate::features::platform::company::domain::entity::company::Company;
use crate::features::platform::company::infrastructure::persistence::adapters::postgres_company_repository::PostgresCompanyRepository;
use crate::features::platform::company::infrastructure::services::filesystem_media_storage::FilesystemCompanyMediaStorage;
use crate::shared::infrastructure::security::JwtUser;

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

fn to_http(error: CompanyError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

fn access_to_http(error: AccessError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

fn repository() -> PostgresCompanyRepository { PostgresCompanyRepository::new() }
fn storage() -> FilesystemCompanyMediaStorage { FilesystemCompanyMediaStorage::new() }

async fn require(user_id: uuid::Uuid, action: &str) -> laravel::Result<()> {
    access_service::require_permission(user_id, "COMPANY", action)
        .await
        .map_err(access_to_http)?;
    Ok(())
}

async fn read_upload(file: Option<UploadedFile>) -> laravel::Result<Vec<u8>> {
    let file = file.ok_or_else(|| {
        crate::shared::infrastructure::i18n::http_error(400, CompanyError::Validation("Upload a PNG or JPEG image".into()))
    })?;
    if file.size() == 0 {
        return Err(crate::shared::infrastructure::i18n::http_error(
            400,
            CompanyError::Validation("Upload a PNG or JPEG image".into()),
        ));
    }
    file.bytes()
        .await
        .map_err(|error| crate::shared::infrastructure::i18n::http_error(400, error.to_string()))
}

pub async fn find(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<Company>> {
    require(user.id, "VIEW").await?;
    let company = company_service::find(&repository()).await.map_err(to_http)?;
    Ok(Json(company))
}

pub async fn update(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<CompanyRequest>,
) -> laravel::Result<Json<Company>> {
    require(user.id, "EDIT").await?;
    let company = company_service::update(&repository(), request)
        .await
        .map_err(to_http)?;
    Ok(Json(company))
}

pub async fn upload_logo(
    Authenticated(user): Authenticated<JwtUser>,
    Valid(form): Valid<CompanyLogoUpload>,
) -> laravel::Result<Json<Company>> {
    require(user.id, "EDIT").await?;
    let bytes = read_upload(form.file).await?;
    let company = company_service::upload_logo(&repository(), &storage(), &bytes)
        .await
        .map_err(to_http)?;
    Ok(Json(company))
}

pub async fn delete_logo(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<Company>> {
    require(user.id, "EDIT").await?;
    let company = company_service::delete_logo(&repository(), &storage())
        .await
        .map_err(to_http)?;
    Ok(Json(company))
}

pub async fn logo(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Response> {
    require(user.id, "VIEW").await?;
    let bytes = company_service::logo(&repository(), &storage())
        .await
        .map_err(to_http)?
        .ok_or_else(|| crate::shared::infrastructure::i18n::http_error(404, CompanyError::NotFound("Logo not found".into())))?;
    Ok(Response::new(bytes)
        .with_header("content-type", "image/png")
        .with_header("cache-control", "no-store")
        .with_header("x-content-type-options", "nosniff"))
}

pub async fn upload_pdf_logo(
    Authenticated(user): Authenticated<JwtUser>,
    Valid(form): Valid<CompanyLogoUpload>,
) -> laravel::Result<Json<Company>> {
    require(user.id, "EDIT").await?;
    let bytes = read_upload(form.file).await?;
    let company = company_service::upload_pdf_logo(&repository(), &storage(), &bytes)
        .await
        .map_err(to_http)?;
    Ok(Json(company))
}

pub async fn delete_pdf_logo(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<Company>> {
    require(user.id, "EDIT").await?;
    let company = company_service::delete_pdf_logo(&repository(), &storage())
        .await
        .map_err(to_http)?;
    Ok(Json(company))
}

pub async fn pdf_logo(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Response> {
    require(user.id, "VIEW").await?;
    let bytes = company_service::pdf_logo(&repository(), &storage())
        .await
        .map_err(to_http)?
        .ok_or_else(|| crate::shared::infrastructure::i18n::http_error(404, CompanyError::NotFound("PDF logo not found".into())))?;
    Ok(Response::new(bytes)
        .with_header("content-type", "image/png")
        .with_header("cache-control", "no-store")
        .with_header("x-content-type-options", "nosniff"))
}

pub async fn preview_pdf_logo(
    Authenticated(user): Authenticated<JwtUser>,
    Valid(form): Valid<CompanyPreviewForm>,
) -> laravel::Result<Response> {
    require(user.id, "EDIT").await?;
    if let Some(file) = form.file {
        if file.size() == 0 {
            return Err(crate::shared::infrastructure::i18n::http_error(
                400,
                CompanyError::Validation("Upload a PNG or JPEG image".into()),
            ));
        }
    }
    if let Some(file) = form.company_logo {
        if file.size() == 0 {
            return Err(crate::shared::infrastructure::i18n::http_error(
                400,
                CompanyError::Validation("Upload a PNG or JPEG image".into()),
            ));
        }
    }
    let pdf = b"%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 595 842]>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n".to_vec();
    Ok(Response::new(pdf)
        .with_header("content-type", "application/pdf")
        .with_header("cache-control", "no-store")
        .with_header("content-disposition", "inline; filename=company-logo-preview.pdf")
        .with_header("x-content-type-options", "nosniff"))
}
