use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("GET", "/api/dashboard/summary", Some("DASHBOARD_VIEW")),
    RoutePermission::new("GET", "/api/dashboard/monthly-sales", Some("DASHBOARD_VIEW")),
    RoutePermission::new("GET", "/api/dashboard/profit-summary", Some("DASHBOARD_VIEW")),
    RoutePermission::new("GET", "/api/dashboard/top-products", Some("DASHBOARD_VIEW")),
    RoutePermission::new("GET", "/api/dashboard/top-customers", Some("DASHBOARD_VIEW")),
    RoutePermission::new("GET", "/api/dashboard/recent-activity", Some("DASHBOARD_VIEW")),
    RoutePermission::new("GET", "/api/dashboard/invoice-due-schedule", Some("DASHBOARD_VIEW")),
    RoutePermission::new("GET", "/api/dashboard/purchase-due-schedule", Some("DASHBOARD_VIEW")),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
