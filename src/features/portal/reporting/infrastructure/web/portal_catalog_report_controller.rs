use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;

use crate::features::portal::application::dto::request::PortalCatalogQuery;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::infrastructure::web::{customer_id, to_http};
use crate::features::portal::reporting::infrastructure::config;
use crate::shared::infrastructure::security::JwtUser;

pub async fn download_catalog_pdf(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<PortalCatalogQuery>,
) -> laravel::Result<Download> {
    let id = customer_id(&user)?;
    let category_ids = query
        .parsed_category_ids()
        .map_err(|message| to_http(PortalError::Validation(message)))?;
    let file = config::catalog_pdf_use_case()
        .execute(id, category_ids.as_deref())
        .await
        .map_err(to_http)?;
    Ok(Download::new(file.file_name, file.bytes).content_type("application/pdf"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/portal/products/catalog/pdf", download_catalog_pdf);
}
