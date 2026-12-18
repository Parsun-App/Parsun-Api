use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;

use super::commercial_catalog_controller_helpers::*;
use crate::features::catalog::products::reporting::application::dto::query::model::CommercialCatalogQuery;
use crate::features::catalog::products::reporting::application::generate_commercial_catalog_pdf::services::GenerateCommercialCatalogPdfUseCaseImpl;
use crate::features::catalog::products::reporting::application::generate_commercial_catalog_pdf::use_case::GenerateCommercialCatalogPdfUseCase;
use crate::features::catalog::products::reporting::domain::ReportError;
use crate::features::catalog::products::reporting::infrastructure::integration::file_storage_media_adapter::FileStorageMediaAdapter;
use crate::features::catalog::products::reporting::infrastructure::pdf::CommercialCatalogPdfGenerator;
use crate::features::catalog::products::reporting::infrastructure::persistence::adapters::CommercialCatalogRepositoryAdapter;
use crate::shared::infrastructure::security::JwtUser;

pub async fn get_catalog_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<CommercialCatalogQuery>,
) -> laravel::Result<Download> {
    let use_case = GenerateCommercialCatalogPdfUseCaseImpl::new(
        CommercialCatalogRepositoryAdapter::new(),
        CommercialCatalogPdfGenerator::new(FileStorageMediaAdapter::new()),
    );
    let pdf = use_case.execute(query).await.map_err(to_http)?;
    Ok(Download::new(
        crate::shared::infrastructure::report::messages::file_name(
            "shared.reports.files.commercialCatalog",
            None,
            "pdf",
        ),
        pdf,
    )
    .content_type("application/pdf"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/inventory/commercial-catalog/pdf", get_catalog_pdf);
}
