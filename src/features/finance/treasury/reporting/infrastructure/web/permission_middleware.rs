use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new(
        "GET",
        "/api/reports/finance/cash-closing/detail/pdf",
        Some("FINANCE_TREASURY_CASH_CLOSING_REPORT_PDF"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/finance/cash-closing/detail/excel",
        Some("FINANCE_TREASURY_CASH_CLOSING_REPORT_PDF"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/finance/cash-closing/summary/pdf",
        Some("FINANCE_TREASURY_CASH_CLOSING_REPORT_PDF"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/finance/cash-closing/summary/excel",
        Some("FINANCE_TREASURY_CASH_CLOSING_REPORT_PDF"),
    ),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
