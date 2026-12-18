use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new(
        "GET",
        "/api/customers/credit/overdue",
        Some("FINANCE_TREASURY_RECEIVABLES_VIEW_DEBT"),
    ),
    RoutePermission::new(
        "GET",
        "/api/customers/*/credit",
        Some("FINANCE_TREASURY_RECEIVABLES_VIEW_DEBT"),
    ),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
