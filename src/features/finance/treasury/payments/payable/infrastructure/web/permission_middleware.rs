use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new(
        "POST",
        "/api/supplier-payments",
        Some("FINANCE_TREASURY_PAYABLES_PAY_WITH_VALIDATION"),
    ),
    RoutePermission::new(
        "POST",
        "/api/supplier-payments/purchases/*/pay",
        Some("FINANCE_TREASURY_PAYABLES_PAY_DIRECT"),
    ),
    RoutePermission::new(
        "POST",
        "/api/supplier-payments/suppliers/*/pay-all",
        Some("FINANCE_TREASURY_PAYABLES_PAY_ALL"),
    ),
    RoutePermission::new(
        "POST",
        "/api/supplier-payments/suppliers/*/pay-partial",
        Some("FINANCE_TREASURY_PAYABLES_PARTIAL_PAYMENT"),
    ),
    RoutePermission::new(
        "POST",
        "/api/supplier-payments/*/approve",
        Some("FINANCE_TREASURY_PAYABLES_APPROVE_PAYMENT"),
    ),
    RoutePermission::new(
        "POST",
        "/api/supplier-payments/*/reject",
        Some("FINANCE_TREASURY_PAYABLES_REJECT_PAYMENT"),
    ),
    RoutePermission::new(
        "GET",
        "/api/supplier-payments",
        Some("FINANCE_TREASURY_PAYABLES_VIEW_DEBT"),
    ),
    RoutePermission::new(
        "DELETE",
        "/api/supplier-payments/*",
        Some("FINANCE_TREASURY_PAYABLES_DELETE"),
    ),
    RoutePermission::new(
        "GET",
        "/api/suppliers/*/balance",
        Some("FINANCE_TREASURY_PAYABLES_VIEW_DEBT"),
    ),
    RoutePermission::new(
        "GET",
        "/api/suppliers/*/balance/transactions",
        Some("FINANCE_TREASURY_PAYABLES_VIEW_DEBT"),
    ),
    RoutePermission::new(
        "POST",
        "/api/suppliers/*/balance/advance",
        Some("FINANCE_TREASURY_PAYABLES_ADVANCE"),
    ),
    RoutePermission::new(
        "POST",
        "/api/suppliers/*/balance/refund",
        Some("FINANCE_TREASURY_PAYABLES_REFUND"),
    ),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
