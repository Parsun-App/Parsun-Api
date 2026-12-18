use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("POST", "/api/categories", Some("CATALOG_CATEGORIES_CREATE")),
    RoutePermission::new("GET", "/api/categories", Some("CATALOG_CATEGORIES_VIEW_LIST")),
    RoutePermission::new("GET", "/api/categories/*", Some("CATALOG_CATEGORIES_VIEW_DETAIL")),
    RoutePermission::new("PUT", "/api/categories/*", Some("CATALOG_CATEGORIES_EDIT")),
    RoutePermission::new("DELETE", "/api/categories/*", Some("CATALOG_CATEGORIES_DELETE")),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
