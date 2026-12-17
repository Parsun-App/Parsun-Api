use laravel::auth::Authenticated;
use laravel::http::{Download, Json};
use laravel::prelude::*;

use crate::features::portal::application::dto::request::ListPortalProductsQuery;
use crate::features::portal::application::dto::response::PortalProductResponse;
use crate::features::catalog::products::reporting::infrastructure::integration::file_storage_media_adapter::FileStorageMediaAdapter;
use crate::features::catalog::products::reporting::infrastructure::pdf::CommercialCatalogPdfGenerator;
use crate::features::portal::application::operations::use_case::{
    GeneratePortalCatalogPdfUseCase, ListProductsUseCase,
};
use crate::features::portal::infrastructure::web::{customer_id, repository, to_http};
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn list_products(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<ListPortalProductsQuery>,
) -> laravel::Result<Json<PageResponse<PortalProductResponse>>> {
    let id = customer_id(&user)?;
    let page = query.page.unwrap_or(0);
    let size = query.size.unwrap_or(20);
    let repo = repository();
    let use_case = ListProductsUseCase::new(&repo);
    let response = use_case
        .execute(id, query.search, query.category_id, page, size)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn download_catalog_pdf(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Download> {
    let id = customer_id(&user)?;
    let use_case = GeneratePortalCatalogPdfUseCase::new(
        repository(),
        CommercialCatalogPdfGenerator::new(FileStorageMediaAdapter::new()),
    );
    let bytes = use_case.execute(id).await.map_err(to_http)?;
    Ok(Download::new("catalogo-comercial.pdf", bytes).content_type("application/pdf"))
}
