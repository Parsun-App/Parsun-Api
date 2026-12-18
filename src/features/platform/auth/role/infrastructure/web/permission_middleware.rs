use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("GET", "/api/roles", Some("ROLES_VIEW_LIST")),
    RoutePermission::new("GET", "/api/roles/options", Some("USERS_VIEW_LIST")),
    RoutePermission::new("GET", "/api/roles/*", Some("ROLES_VIEW_DETAIL")),
    RoutePermission::new("POST", "/api/roles", Some("ROLES_CREATE")),
    RoutePermission::new("PUT", "/api/roles/*", Some("ROLES_EDIT")),
    RoutePermission::new("DELETE", "/api/roles/*", Some("ROLES_DELETE")),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
