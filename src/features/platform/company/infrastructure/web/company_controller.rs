use laravel::auth::Authenticated;
use laravel::http::{Json, Response, UploadedFile};
use laravel::prelude::*;

use super::company_controller_helpers::*;
use crate::features::platform::company::application::dto::request::company_request::CompanyRequest;
pub use crate::features::platform::company::application::dto::request::company_requests::{
    CompanyLogoUpload, CompanyPreviewForm,
};
use crate::features::platform::company::application::exceptions::CompanyError;
use crate::features::platform::company::application::services::company_service;
use crate::features::platform::company::domain::entity::company::Company;
use crate::features::platform::company::infrastructure::persistence::adapters::postgres_company_repository::PostgresCompanyRepository;
use crate::features::platform::company::infrastructure::services::filesystem_media_storage::FilesystemCompanyMediaStorage;
use crate::shared::infrastructure::security::JwtUser;

pub async fn find(Authenticated(_user): Authenticated<JwtUser>) -> laravel::Result<Json<Company>> {
    let company = company_service::find(&repository()).await.map_err(to_http)?;
    Ok(Json(company))
}

pub async fn update(
    Authenticated(_user): Authenticated<JwtUser>,
    Json(request): Json<CompanyRequest>,
) -> laravel::Result<Json<Company>> {
    let company = company_service::update(&repository(), request).await.map_err(to_http)?;
    Ok(Json(company))
}

pub async fn upload_logo(
    Authenticated(_user): Authenticated<JwtUser>,
    Valid(form): Valid<CompanyLogoUpload>,
) -> laravel::Result<Json<Company>> {
    let bytes = read_upload(form.file).await?;
    let company = company_service::upload_logo(&repository(), &storage(), &bytes)
        .await
        .map_err(to_http)?;
    Ok(Json(company))
}

pub async fn delete_logo(Authenticated(_user): Authenticated<JwtUser>) -> laravel::Result<Json<Company>> {
    let company = company_service::delete_logo(&repository(), &storage())
        .await
        .map_err(to_http)?;
    Ok(Json(company))
}

pub async fn logo(Authenticated(_user): Authenticated<JwtUser>) -> laravel::Result<Response> {
    let bytes = company_service::logo(&repository(), &storage())
        .await
        .map_err(to_http)?
        .ok_or_else(|| {
            crate::shared::infrastructure::i18n::http_error(404, CompanyError::NotFound("Logo not found".into()))
        })?;
    Ok(Response::new(bytes)
        .with_header("content-type", "image/png")
        .with_header("cache-control", "no-store")
        .with_header("x-content-type-options", "nosniff"))
}

pub async fn upload_pdf_logo(
    Authenticated(_user): Authenticated<JwtUser>,
    Valid(form): Valid<CompanyLogoUpload>,
) -> laravel::Result<Json<Company>> {
    let bytes = read_upload(form.file).await?;
    let company = company_service::upload_pdf_logo(&repository(), &storage(), &bytes)
        .await
        .map_err(to_http)?;
    Ok(Json(company))
}

pub async fn delete_pdf_logo(Authenticated(_user): Authenticated<JwtUser>) -> laravel::Result<Json<Company>> {
    let company = company_service::delete_pdf_logo(&repository(), &storage())
        .await
        .map_err(to_http)?;
    Ok(Json(company))
}

pub async fn pdf_logo(Authenticated(_user): Authenticated<JwtUser>) -> laravel::Result<Response> {
    let bytes = company_service::pdf_logo(&repository(), &storage())
        .await
        .map_err(to_http)?
        .ok_or_else(|| {
            crate::shared::infrastructure::i18n::http_error(404, CompanyError::NotFound("PDF logo not found".into()))
        })?;
    Ok(Response::new(bytes)
        .with_header("content-type", "image/png")
        .with_header("cache-control", "no-store")
        .with_header("x-content-type-options", "nosniff"))
}

pub async fn preview_pdf_logo(
    Authenticated(_user): Authenticated<JwtUser>,
    Valid(form): Valid<CompanyPreviewForm>,
) -> laravel::Result<Response> {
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
    let pdf = company_service::pdf_logo_preview();
    Ok(Response::new(pdf)
        .with_header("content-type", "application/pdf")
        .with_header("cache-control", "no-store")
        .with_header("content-disposition", "inline; filename=company-logo-preview.pdf")
        .with_header("x-content-type-options", "nosniff"))
}
