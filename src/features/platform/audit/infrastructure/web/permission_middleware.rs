use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("GET", "/api/audit-events", Some("AUDIT_TRAIL_VIEW_LIST")),
    RoutePermission::new("GET", "/api/audit-events/filter-options", Some("AUDIT_TRAIL_VIEW_LIST")),
    RoutePermission::new("GET", "/api/audit-events/*", Some("AUDIT_TRAIL_VIEW_LIST")),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
