use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new(
        "POST",
        "/api/payments",
        Some("FINANCE_TREASURY_RECEIVABLES_PAY_WITH_VALIDATION"),
    ),
    RoutePermission::new("GET", "/api/payments", Some("FINANCE_TREASURY_RECEIVABLES_VIEW_LIST")),
    RoutePermission::new("GET", "/api/payments/*", Some("FINANCE_TREASURY_RECEIVABLES_VIEW_DEBT")),
    RoutePermission::new(
        "POST",
        "/api/payments/*/approve",
        Some("FINANCE_TREASURY_RECEIVABLES_APPROVE_PAYMENT"),
    ),
    RoutePermission::new(
        "POST",
        "/api/payments/*/reject",
        Some("FINANCE_TREASURY_RECEIVABLES_REJECT_PAYMENT"),
    ),
    RoutePermission::new(
        "POST",
        "/api/payments/invoices/*/pay",
        Some("FINANCE_TREASURY_RECEIVABLES_PAY_DIRECT"),
    ),
    RoutePermission::new(
        "POST",
        "/api/payments/customers/*/pay-all",
        Some("FINANCE_TREASURY_RECEIVABLES_PAY_ALL"),
    ),
    RoutePermission::new(
        "POST",
        "/api/payments/customers/*/pay-partial",
        Some("FINANCE_TREASURY_RECEIVABLES_PARTIAL_PAYMENT"),
    ),
    RoutePermission::new("PUT", "/api/payments/*", Some("FINANCE_TREASURY_RECEIVABLES_EDIT")),
    RoutePermission::new("DELETE", "/api/payments/*", Some("FINANCE_TREASURY_RECEIVABLES_DELETE")),
    RoutePermission::new(
        "GET",
        "/api/reports/finance/payments/*/pdf",
        Some("FINANCE_TREASURY_RECEIVABLES_REPORT_PDF"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/finance/payment-history/pdf",
        Some("FINANCE_TREASURY_RECEIVABLES_REPORT_PDF"),
    ),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
