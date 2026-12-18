use laravel::http::{Json, Request, Response};
use laravel::prelude::*;

use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::auth::token::infrastructure::config::jwt_token_service::decode_access_token;
use crate::shared::infrastructure::i18n;

const IDENTITY_PREFIXES: &[&str] = &["users/", "company/"];

pub async fn show(Params(path): Params<String>, request: Request) -> laravel::Result<Response> {
    let path = normalize(&path)?;
    if IDENTITY_PREFIXES.iter().any(|prefix| path.starts_with(prefix)) {
        return Err(not_found());
    }
    if !path.starts_with("products/") {
        authorize_staff(&request, &path).await?;
    }

    let disk = crate::shared::infrastructure::storage::uploads()
        .map_err(|error| i18n::http_error(500, error.to_string()))?;
    let bytes = match disk.get(&path).await {
        Ok(bytes) => bytes,
        Err(error) if error.is::<laravel::storage::NotFound>() => return Err(not_found()),
        Err(error) => return Err(i18n::http_error(500, error.to_string())),
    };

    Ok(Response::new(bytes.to_vec())
        .with_header("content-type", content_type(&path))
        .with_header("cache-control", "private, no-store")
        .with_header("x-content-type-options", "nosniff"))
}

fn normalize(path: &str) -> laravel::Result<String> {
    if path.is_empty()
        || path.starts_with('/')
        || path.contains('\\')
        || path.split('/').any(|segment| segment == ".." || segment == ".")
    {
        return Err(not_found());
    }
    Ok(path.to_owned())
}

async fn authorize_staff(request: &Request, path: &str) -> laravel::Result<()> {
    let token = request
        .bearer_token()
        .ok_or_else(|| i18n::http_error(401, i18n::text("auth.authentication_required")))?;
    let user = decode_access_token(token)?;
    let access = access_service::resolve(user.id)
        .await
        .map_err(|_| i18n::http_error(403, i18n::text("errors.forbidden")))?;
    let allowed = if path.starts_with("payments/") {
        access.permissions.iter().any(|code| {
            code.starts_with("FINANCE_TREASURY_RECEIVABLES_")
                || code.starts_with("FINANCE_TREASURY_PAYABLES_")
        })
    } else {
        access.permissions.contains("CATALOG_PRODUCTS_VIEW_DETAIL")
    };
    if !allowed {
        return Err(i18n::http_error(403, i18n::text("errors.forbidden")));
    }
    Ok(())
}

fn content_type(path: &str) -> &'static str {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg"
    } else if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".gif") {
        "image/gif"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else if lower.ends_with(".pdf") {
        "application/pdf"
    } else {
        "application/octet-stream"
    }
}

fn not_found() -> laravel::Error {
    i18n::http_error(404, "File not found")
}
