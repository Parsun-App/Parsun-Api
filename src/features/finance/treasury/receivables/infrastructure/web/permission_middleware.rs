use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new(
        "GET",
        "/api/receivables/summary",
        Some("FINANCE_TREASURY_RECEIVABLES_VIEW_LIST"),
    ),
    RoutePermission::new(
        "GET",
        "/api/receivables/customers",
        Some("FINANCE_TREASURY_RECEIVABLES_VIEW_LIST"),
    ),
    RoutePermission::new(
        "GET",
        "/api/receivables/customers/*",
        Some("FINANCE_TREASURY_RECEIVABLES_VIEW_DEBT"),
    ),
    RoutePermission::new(
        "GET",
        "/api/receivables/customers/*/invoices",
        Some("FINANCE_TREASURY_RECEIVABLES_VIEW_DEBT"),
    ),
    RoutePermission::new(
        "GET",
        "/api/receivables/payments/pending",
        Some("FINANCE_TREASURY_RECEIVABLES_VIEW_DEBT"),
    ),
    RoutePermission::new(
        "GET",
        "/api/receivables/payments/history",
        Some("FINANCE_TREASURY_RECEIVABLES_VIEW_DEBT"),
    ),
    RoutePermission::new(
        "GET",
        "/api/receivables/customers/*/payment-history",
        Some("FINANCE_TREASURY_RECEIVABLES_VIEW_DEBT"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/finance/accounts-receivable/pdf",
        Some("FINANCE_TREASURY_RECEIVABLES_REPORT_PDF"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/finance/collections/pdf",
        Some("FINANCE_TREASURY_RECEIVABLES_REPORT_PDF"),
    ),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
