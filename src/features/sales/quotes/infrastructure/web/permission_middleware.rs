use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("GET", "/api/quotes", Some("SALES_QUOTES_VIEW_LIST")),
    RoutePermission::new("GET", "/api/quotes/warehouses", Some("SALES_QUOTES_VIEW_DETAIL")),
    RoutePermission::new("GET", "/api/quotes/*", Some("SALES_QUOTES_VIEW_DETAIL")),
    RoutePermission::new("POST", "/api/quotes", Some("SALES_QUOTES_CREATE")),
    RoutePermission::new("PUT", "/api/quotes/*", Some("SALES_QUOTES_EDIT")),
    RoutePermission::new("PUT", "/api/quotes/*/cancel", Some("SALES_QUOTES_CANCEL")),
    RoutePermission::new("DELETE", "/api/quotes/*", Some("SALES_QUOTES_DELETE")),
    RoutePermission::new(
        "POST",
        "/api/quotes/*/convert-to-order",
        Some("SALES_QUOTES_CONVERT_TO_ORDER"),
    ),
    RoutePermission::new(
        "POST",
        "/api/quotes/*/convert-to-invoice",
        Some("SALES_QUOTES_CONVERT_TO_INVOICE"),
    ),
    RoutePermission::new("GET", "/api/reports/quotes/*/pdf", Some("SALES_QUOTES_DOWNLOAD_PDF")),
    RoutePermission::new("GET", "/api/reports/quotes/pdf", Some("SALES_QUOTES_REPORT_PDF")),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
