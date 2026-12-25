use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("POST", "/api/products", Some("CATALOG_PRODUCTS_CREATE")),
    RoutePermission::new("GET", "/api/products", Some("CATALOG_PRODUCTS_VIEW_LIST")),
    RoutePermission::new("GET", "/api/products/low-stock", Some("CATALOG_PRODUCTS_VIEW_LIST")),
    RoutePermission::new("GET", "/api/products/by-code", Some("CATALOG_PRODUCTS_VIEW_LIST")),
    RoutePermission::new("GET", "/api/products/*", Some("CATALOG_PRODUCTS_VIEW_DETAIL")),
    RoutePermission::new("PUT", "/api/products/*", Some("CATALOG_PRODUCTS_EDIT")),
    RoutePermission::new("DELETE", "/api/products/*", Some("CATALOG_PRODUCTS_DELETE")),
    RoutePermission::new("GET", "/api/products/*/stock", Some("CATALOG_PRODUCTS_VIEW_DETAIL")),
    RoutePermission::new("POST", "/api/products/*/photo", Some("CATALOG_PRODUCTS_EDIT")),
    RoutePermission::new("DELETE", "/api/products/*/photo", Some("CATALOG_PRODUCTS_EDIT")),
    RoutePermission::new(
        "GET",
        "/api/reports/inventory/commercial-catalog/pdf",
        Some("CATALOG_PRODUCTS_COMMERCIAL_CATALOG_PDF"),
    ),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
