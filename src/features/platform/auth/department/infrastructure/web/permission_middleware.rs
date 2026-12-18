use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("GET", "/api/departments", Some("DEPARTMENTS_VIEW_LIST")),
    RoutePermission::new("GET", "/api/departments/options", Some("USERS_VIEW_LIST")),
    RoutePermission::new("GET", "/api/departments/*", Some("DEPARTMENTS_VIEW_DETAIL")),
    RoutePermission::new("POST", "/api/departments", Some("DEPARTMENTS_CREATE")),
    RoutePermission::new("PUT", "/api/departments/*", Some("DEPARTMENTS_EDIT")),
    RoutePermission::new("DELETE", "/api/departments/*", Some("DEPARTMENTS_DELETE")),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
