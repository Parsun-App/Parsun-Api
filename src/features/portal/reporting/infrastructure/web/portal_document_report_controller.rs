use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;

use crate::features::portal::infrastructure::web::{customer_id, parse_id, to_http};
use crate::features::portal::reporting::infrastructure::config;
use crate::shared::infrastructure::security::JwtUser;

pub async fn download_order_pdf(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Download> {
    let customer = customer_id(&user)?;
    let order_id = parse_id(id)?;
    let file = config::order_pdf_use_case()
        .execute(customer, order_id)
        .await
        .map_err(to_http)?;
    Ok(Download::new(file.file_name, file.bytes).content_type("application/pdf"))
}

pub async fn download_quote_pdf(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Download> {
    let customer = customer_id(&user)?;
    let quote_id = parse_id(id)?;
    let file = config::quote_pdf_use_case()
        .execute(customer, quote_id)
        .await
        .map_err(to_http)?;
    Ok(Download::new(file.file_name, file.bytes).content_type("application/pdf"))
}

pub async fn download_invoice_pdf(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Download> {
    let customer = customer_id(&user)?;
    let invoice_id = parse_id(id)?;
    let file = config::invoice_pdf_use_case()
        .execute(customer, invoice_id)
        .await
        .map_err(to_http)?;
    Ok(Download::new(file.file_name, file.bytes).content_type("application/pdf"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/portal/orders/{id}/pdf", download_order_pdf);
    route.get("/portal/quotes/{id}/pdf", download_quote_pdf);
    route.get("/portal/invoices/{id}/pdf", download_invoice_pdf);
}
