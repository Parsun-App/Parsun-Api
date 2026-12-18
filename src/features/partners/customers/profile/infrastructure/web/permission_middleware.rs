use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("POST", "/api/customers", Some("CONTACTS_CUSTOMERS_CREATE")),
    RoutePermission::new("GET", "/api/customers", Some("CONTACTS_CUSTOMERS_VIEW_LIST")),
    RoutePermission::new("GET", "/api/customers/picker", Some("CONTACTS_CUSTOMERS_VIEW_LIST")),
    RoutePermission::new("GET", "/api/customers/*", Some("CONTACTS_CUSTOMERS_VIEW_DETAIL")),
    RoutePermission::new("PUT", "/api/customers/*", Some("CONTACTS_CUSTOMERS_EDIT")),
    RoutePermission::new(
        "PUT",
        "/api/customers/*/portal-password",
        Some("CONTACTS_CUSTOMERS_EDIT"),
    ),
    RoutePermission::new("DELETE", "/api/customers/*", Some("CONTACTS_CUSTOMERS_DELETE")),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
