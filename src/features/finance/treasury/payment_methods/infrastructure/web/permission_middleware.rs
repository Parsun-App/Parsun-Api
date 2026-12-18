use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new(
        "POST",
        "/api/payment-methods",
        Some("FINANCE_TREASURY_PAYMENT_METHODS_CREATE"),
    ),
    RoutePermission::new(
        "GET",
        "/api/payment-methods",
        Some("FINANCE_TREASURY_PAYMENT_METHODS_VIEW_LIST"),
    ),
    RoutePermission::new(
        "GET",
        "/api/payment-methods/*",
        Some("FINANCE_TREASURY_PAYMENT_METHODS_VIEW_DETAIL"),
    ),
    RoutePermission::new(
        "PUT",
        "/api/payment-methods/*",
        Some("FINANCE_TREASURY_PAYMENT_METHODS_EDIT"),
    ),
    RoutePermission::new(
        "PATCH",
        "/api/payment-methods/*/toggle",
        Some("FINANCE_TREASURY_PAYMENT_METHODS_EDIT"),
    ),
    RoutePermission::new(
        "DELETE",
        "/api/payment-methods/*",
        Some("FINANCE_TREASURY_PAYMENT_METHODS_DELETE"),
    ),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
