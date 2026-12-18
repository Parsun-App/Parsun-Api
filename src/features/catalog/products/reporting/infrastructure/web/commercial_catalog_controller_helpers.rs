use crate::features::catalog::products::reporting::application::dto::query::model::CommercialCatalogQuery;
use crate::features::catalog::products::reporting::application::generate_commercial_catalog_pdf::services::GenerateCommercialCatalogPdfUseCaseImpl;
use crate::features::catalog::products::reporting::application::generate_commercial_catalog_pdf::use_case::GenerateCommercialCatalogPdfUseCase;
use crate::features::catalog::products::reporting::domain::ReportError;
use crate::features::catalog::products::reporting::infrastructure::integration::file_storage_media_adapter::FileStorageMediaAdapter;
use crate::features::catalog::products::reporting::infrastructure::pdf::CommercialCatalogPdfGenerator;
use crate::features::catalog::products::reporting::infrastructure::persistence::adapters::CommercialCatalogRepositoryAdapter;
use crate::shared::infrastructure::security::JwtUser;
use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;

pub(crate) fn to_http(error: ReportError) -> laravel::Error {
    let status = match &error {
        ReportError::Validation(_) => 400,
        ReportError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}
