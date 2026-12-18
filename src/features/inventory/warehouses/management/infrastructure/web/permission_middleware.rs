use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("POST", "/api/warehouses", Some("INVENTORY_WAREHOUSES_CREATE")),
    RoutePermission::new("GET", "/api/warehouses", Some("INVENTORY_WAREHOUSES_VIEW_LIST")),
    RoutePermission::new("GET", "/api/warehouses/options", Some("INVENTORY_WAREHOUSES_VIEW_LIST")),
    RoutePermission::new("GET", "/api/warehouses/*", Some("INVENTORY_WAREHOUSES_VIEW_DETAIL")),
    RoutePermission::new("PUT", "/api/warehouses/*", Some("INVENTORY_WAREHOUSES_EDIT")),
    RoutePermission::new("DELETE", "/api/warehouses/*", Some("INVENTORY_WAREHOUSES_DELETE")),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
