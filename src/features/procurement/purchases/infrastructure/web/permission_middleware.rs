use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("POST", "/api/purchases", Some("PURCHASES_CREATE")),
    RoutePermission::new("GET", "/api/purchases", Some("PURCHASES_VIEW_LIST")),
    RoutePermission::new("GET", "/api/purchases/products", Some("PURCHASES_VIEW_LIST")),
    RoutePermission::new("GET", "/api/purchases/*", Some("PURCHASES_VIEW_DETAIL")),
    RoutePermission::new("PUT", "/api/purchases/*", Some("PURCHASES_EDIT")),
    RoutePermission::new("PUT", "/api/purchases/*/fabricate", Some("PURCHASES_EDIT")),
    RoutePermission::new("PUT", "/api/purchases/*/send", Some("PURCHASES_EDIT")),
    RoutePermission::new("PUT", "/api/purchases/*/receive", Some("PURCHASES_EDIT")),
    RoutePermission::new("PUT", "/api/purchases/*/confirm", Some("PURCHASES_CONFIRM")),
    RoutePermission::new("PUT", "/api/purchases/*/cancel", Some("PURCHASES_CANCEL")),
    RoutePermission::new("DELETE", "/api/purchases/*", Some("PURCHASES_DELETE")),
    RoutePermission::new("POST", "/api/purchases/*/returns", Some("PURCHASES_RETURNS_CREATE")),
    RoutePermission::new("GET", "/api/purchases/*/returns", Some("PURCHASES_RETURNS_VIEW_LIST")),
    RoutePermission::new("GET", "/api/purchases/*/returns/*", Some("PURCHASES_RETURNS_VIEW_LIST")),
    RoutePermission::new("PUT", "/api/purchases/*/returns/*/cancel", Some("PURCHASES_RETURNS_DELETE")),
    RoutePermission::new("GET", "/api/purchase-returns", Some("PURCHASES_RETURNS_VIEW_LIST")),
    RoutePermission::new("POST", "/api/purchase-returns", Some("PURCHASES_RETURNS_CREATE")),
    RoutePermission::new("GET", "/api/purchase-returns/*", Some("PURCHASES_RETURNS_VIEW_DETAIL")),
    RoutePermission::new("PUT", "/api/purchase-returns/*/cancel", Some("PURCHASES_RETURNS_DELETE")),
    RoutePermission::new("GET", "/api/reports/purchase-returns/*/pdf", Some("PURCHASES_RETURNS_DOWNLOAD_PDF")),
    RoutePermission::new("GET", "/api/reports/purchase-returns/pdf", Some("PURCHASES_RETURNS_REPORT_PDF")),
    RoutePermission::new(
        "GET",
        "/api/reports/purchases/inventory/pdf",
        Some("PURCHASES_REPORT_PDF"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/purchases/inventory/excel",
        Some("PURCHASES_REPORT_PDF"),
    ),
    RoutePermission::new("GET", "/api/reports/purchases/pdf", Some("PURCHASES_REPORT_PDF")),
    RoutePermission::new("GET", "/api/reports/purchases/*/pdf", Some("PURCHASES_DOWNLOAD_PDF")),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
