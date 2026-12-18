use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new(
        "GET",
        "/api/customers/*/warehouses",
        Some("INVENTORY_WAREHOUSES_VIEW_LIST"),
    ),
    RoutePermission::new(
        "POST",
        "/api/customers/*/warehouses/*",
        Some("INVENTORY_WAREHOUSES_EDIT"),
    ),
    RoutePermission::new(
        "DELETE",
        "/api/customers/*/warehouses/*",
        Some("INVENTORY_WAREHOUSES_EDIT"),
    ),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
