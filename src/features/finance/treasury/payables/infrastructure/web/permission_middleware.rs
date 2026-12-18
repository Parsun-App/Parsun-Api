use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new(
        "GET",
        "/api/payables/summary",
        Some("FINANCE_TREASURY_PAYABLES_VIEW_LIST"),
    ),
    RoutePermission::new(
        "GET",
        "/api/payables/suppliers",
        Some("FINANCE_TREASURY_PAYABLES_VIEW_LIST"),
    ),
    RoutePermission::new(
        "GET",
        "/api/payables/suppliers/*",
        Some("FINANCE_TREASURY_PAYABLES_VIEW_DEBT"),
    ),
    RoutePermission::new(
        "GET",
        "/api/payables/suppliers/*/purchases",
        Some("FINANCE_TREASURY_PAYABLES_VIEW_DEBT"),
    ),
    RoutePermission::new(
        "GET",
        "/api/payables/payments/history",
        Some("FINANCE_TREASURY_PAYABLES_VIEW_DEBT"),
    ),
    RoutePermission::new(
        "GET",
        "/api/payables/suppliers/*/payment-history",
        Some("FINANCE_TREASURY_PAYABLES_VIEW_DEBT"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/finance/accounts-payable/pdf",
        Some("FINANCE_TREASURY_PAYABLES_REPORT_PDF"),
    ),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
