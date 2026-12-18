use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("POST", "/api/auth/register", Some("USERS_CREATE")),
    RoutePermission::new("PUT", "/api/auth/profile", None),
    RoutePermission::new("PATCH", "/api/auth/change-password", None),
    RoutePermission::new("PATCH", "/api/auth/profile/email", None),
    RoutePermission::new("POST", "/api/auth/email-verification/resend", None),
    RoutePermission::new("GET", "/api/auth/profile/photo", None),
    RoutePermission::new("POST", "/api/auth/profile/photo", None),
    RoutePermission::new("DELETE", "/api/auth/profile/photo", None),
    RoutePermission::new("GET", "/api/users", Some("USERS_VIEW_LIST")),
    RoutePermission::new("POST", "/api/users", Some("USERS_CREATE")),
    RoutePermission::new("GET", "/api/users/*", Some("USERS_VIEW_DETAIL")),
    RoutePermission::new("PUT", "/api/users/*", Some("USERS_EDIT")),
    RoutePermission::new("DELETE", "/api/users/*", Some("USERS_DELETE")),
    RoutePermission::new("PUT", "/api/users/*/email", Some("USERS_EDIT")),
    RoutePermission::new("PUT", "/api/users/*/password", Some("USERS_EDIT")),
    RoutePermission::new("GET", "/api/users/*/photo", Some("USERS_VIEW_DETAIL")),
    RoutePermission::new("POST", "/api/users/*/photo", Some("USERS_EDIT")),
    RoutePermission::new("DELETE", "/api/users/*/photo", Some("USERS_EDIT")),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
