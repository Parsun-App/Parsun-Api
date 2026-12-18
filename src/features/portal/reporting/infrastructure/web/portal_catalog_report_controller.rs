use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;

use crate::features::catalog::products::reporting::infrastructure::integration::file_storage_media_adapter::FileStorageMediaAdapter;
use crate::features::catalog::products::reporting::infrastructure::pdf::CommercialCatalogPdfGenerator;
use crate::features::portal::infrastructure::web::{customer_id, repository, to_http};
use crate::features::portal::reporting::application::GeneratePortalCatalogPdfUseCase;
use crate::shared::infrastructure::security::JwtUser;

pub async fn download_catalog_pdf(Authenticated(user): Authenticated<JwtUser>) -> laravel::Result<Download> {
    let id = customer_id(&user)?;
    let use_case = GeneratePortalCatalogPdfUseCase::new(
        repository(),
        CommercialCatalogPdfGenerator::new(FileStorageMediaAdapter::new()),
    );
    let bytes = use_case.execute(id).await.map_err(to_http)?;
    Ok(Download::new(
        crate::shared::infrastructure::report::messages::file_name(
            "shared.reports.files.commercialCatalog",
            None,
            "pdf",
        ),
        bytes,
    )
    .content_type("application/pdf"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/portal/products/catalog/pdf", download_catalog_pdf);
}
