use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("POST", "/api/price-types", Some("CATALOG_PRICES_CREATE")),
    RoutePermission::new("GET", "/api/price-types", Some("CATALOG_PRICES_VIEW_LIST")),
    RoutePermission::new("GET", "/api/price-types/*", Some("CATALOG_PRICES_VIEW_DETAIL")),
    RoutePermission::new("PUT", "/api/price-types/*", Some("CATALOG_PRICES_EDIT")),
    RoutePermission::new("DELETE", "/api/price-types/*", Some("CATALOG_PRICES_DELETE")),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
