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
use laravel::auth::Authenticated;
use laravel::http::{Json, Response, UploadedFile};
use laravel::prelude::*;

pub(crate) fn to_http(error: CompanyError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

pub(crate) fn repository() -> PostgresCompanyRepository {
    PostgresCompanyRepository::new()
}

pub(crate) fn storage() -> FilesystemCompanyMediaStorage {
    FilesystemCompanyMediaStorage::new()
}

pub(crate) async fn read_upload(file: Option<UploadedFile>) -> laravel::Result<Vec<u8>> {
    let file = file.ok_or_else(|| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            CompanyError::Validation("Upload a PNG or JPEG image".into()),
        )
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
