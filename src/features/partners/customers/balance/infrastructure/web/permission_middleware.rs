use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new(
        "GET",
        "/api/customers/*/balance",
        Some("CONTACTS_CUSTOMERS_VIEW_BALANCE"),
    ),
    RoutePermission::new(
        "GET",
        "/api/customers/*/balance/transactions",
        Some("CONTACTS_CUSTOMERS_BALANCE"),
    ),
    RoutePermission::new(
        "POST",
        "/api/customers/*/balance/add",
        Some("CONTACTS_CUSTOMERS_BALANCE"),
    ),
    RoutePermission::new(
        "POST",
        "/api/customers/*/balance/advance",
        Some("FINANCE_TREASURY_RECEIVABLES_ADVANCE"),
    ),
    RoutePermission::new(
        "POST",
        "/api/customers/*/balance/refund",
        Some("FINANCE_TREASURY_RECEIVABLES_REFUND"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/customers/balance-movements/pdf",
        Some("CONTACTS_CUSTOMERS_REPORT_BALANCE"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/customers/balance-movements/excel",
        Some("CONTACTS_CUSTOMERS_REPORT_BALANCE"),
    ),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
