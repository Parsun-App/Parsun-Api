use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("GET", "/api/company", Some("COMPANY_VIEW")),
    RoutePermission::new("PUT", "/api/company", Some("COMPANY_EDIT")),
    RoutePermission::new("POST", "/api/company/logo", Some("COMPANY_EDIT")),
    RoutePermission::new("DELETE", "/api/company/logo", Some("COMPANY_EDIT")),
    RoutePermission::new("GET", "/api/company/logo", Some("COMPANY_VIEW")),
    RoutePermission::new("POST", "/api/company/pdf-logo", Some("COMPANY_EDIT")),
    RoutePermission::new("DELETE", "/api/company/pdf-logo", Some("COMPANY_EDIT")),
    RoutePermission::new("GET", "/api/company/pdf-logo", Some("COMPANY_VIEW")),
    RoutePermission::new("POST", "/api/company/pdf-logo/preview", Some("COMPANY_EDIT")),
    RoutePermission::new("GET", "/api/company/settings", Some("COMPANY_VIEW")),
    RoutePermission::new("PUT", "/api/company/settings", Some("COMPANY_EDIT")),
    RoutePermission::new("GET", "/api/company/units", Some("COMPANY_VIEW")),
    RoutePermission::new("GET", "/api/company/units/presets", Some("COMPANY_VIEW")),
    RoutePermission::new("PUT", "/api/company/units", Some("COMPANY_EDIT")),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
