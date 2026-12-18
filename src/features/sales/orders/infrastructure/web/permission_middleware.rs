use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("GET", "/api/orders", Some("SALES_ORDERS_VIEW_LIST")),
    RoutePermission::new("GET", "/api/orders/*", Some("SALES_ORDERS_VIEW_DETAIL")),
    RoutePermission::new("POST", "/api/orders", Some("SALES_ORDERS_CREATE")),
    RoutePermission::new("PUT", "/api/orders/*", Some("SALES_ORDERS_EDIT")),
    RoutePermission::new("PUT", "/api/orders/*/confirm", Some("SALES_ORDERS_CONFIRM")),
    RoutePermission::new("PUT", "/api/orders/*/cancel", Some("SALES_ORDERS_CANCEL")),
    RoutePermission::new(
        "POST",
        "/api/orders/*/convert-to-invoice",
        Some("SALES_ORDERS_CONVERT_TO_INVOICE"),
    ),
    RoutePermission::new("DELETE", "/api/orders/*", Some("SALES_ORDERS_DELETE")),
    RoutePermission::new("GET", "/api/reports/orders/*/pdf", Some("SALES_ORDERS_DOWNLOAD_PDF")),
    RoutePermission::new("GET", "/api/reports/orders/pdf", Some("SALES_ORDERS_REPORT_PDF")),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
