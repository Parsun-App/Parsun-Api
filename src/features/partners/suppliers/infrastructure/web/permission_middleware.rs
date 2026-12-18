use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("POST", "/api/suppliers", Some("CONTACTS_SUPPLIERS_CREATE")),
    RoutePermission::new("GET", "/api/suppliers", Some("CONTACTS_SUPPLIERS_VIEW_LIST")),
    RoutePermission::new("GET", "/api/suppliers/*", Some("CONTACTS_SUPPLIERS_VIEW_DETAIL")),
    RoutePermission::new("PUT", "/api/suppliers/*", Some("CONTACTS_SUPPLIERS_EDIT")),
    RoutePermission::new("DELETE", "/api/suppliers/*", Some("CONTACTS_SUPPLIERS_DELETE")),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
