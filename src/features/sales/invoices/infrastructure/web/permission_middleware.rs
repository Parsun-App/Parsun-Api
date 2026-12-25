use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("POST", "/api/invoices", Some("SALES_INVOICES_INVOICES_CREATE")),
    RoutePermission::new("GET", "/api/invoices", Some("SALES_INVOICES_INVOICES_VIEW_LIST")),
    RoutePermission::new("GET", "/api/invoices/*", Some("SALES_INVOICES_INVOICES_VIEW_DETAIL")),
    RoutePermission::new("PUT", "/api/invoices/*/cancel", Some("SALES_INVOICES_INVOICES_CANCEL")),
    RoutePermission::new(
        "PUT",
        "/api/invoices/*/confirm",
        Some("SALES_INVOICES_INVOICES_CONFIRM"),
    ),
    RoutePermission::new("PUT", "/api/invoices/*", Some("SALES_INVOICES_INVOICES_EDIT")),
    RoutePermission::new(
        "POST",
        "/api/invoices/*/duplicate",
        Some("SALES_INVOICES_INVOICES_DUPLICATE"),
    ),
    RoutePermission::new("DELETE", "/api/invoices/*", Some("SALES_INVOICES_INVOICES_DELETE")),
    RoutePermission::new(
        "GET",
        "/api/reports/invoices/*/pdf",
        Some("SALES_INVOICES_INVOICES_DOWNLOAD_PDF"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/invoices/pdf",
        Some("SALES_INVOICES_INVOICES_REPORT_PDF"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/sales/pdf",
        Some("SALES_INVOICES_INVOICES_REPORT_SALES"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/sales/excel",
        Some("SALES_INVOICES_INVOICES_REPORT_SALES"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/sales/top-products/pdf",
        Some("SALES_INVOICES_INVOICES_REPORT_TOP_PRODUCTS"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/sales/top-products/excel",
        Some("SALES_INVOICES_INVOICES_REPORT_TOP_PRODUCTS"),
    ),
    RoutePermission::new("POST", "/api/invoices/*/returns", Some("SALES_INVOICES_RETURNS_CREATE")),
    RoutePermission::new(
        "GET",
        "/api/invoices/*/returns",
        Some("SALES_INVOICES_RETURNS_VIEW_LIST"),
    ),
    RoutePermission::new(
        "GET",
        "/api/invoices/*/returns/*",
        Some("SALES_INVOICES_RETURNS_VIEW_DETAIL"),
    ),
    RoutePermission::new(
        "PUT",
        "/api/invoices/*/returns/*/cancel",
        Some("SALES_INVOICES_RETURNS_DELETE"),
    ),
    RoutePermission::new(
        "POST",
        "/api/invoices/*/credit-notes",
        Some("SALES_INVOICES_CREDIT_NOTES_CREATE"),
    ),
    RoutePermission::new(
        "GET",
        "/api/invoices/*/credit-notes",
        Some("SALES_INVOICES_CREDIT_NOTES_VIEW_LIST"),
    ),
    RoutePermission::new(
        "GET",
        "/api/invoices/*/credit-notes/*",
        Some("SALES_INVOICES_CREDIT_NOTES_VIEW_DETAIL"),
    ),
    RoutePermission::new(
        "DELETE",
        "/api/invoices/*/credit-notes/*",
        Some("SALES_INVOICES_CREDIT_NOTES_DELETE"),
    ),
    RoutePermission::new(
        "POST",
        "/api/invoices/*/debit-notes",
        Some("SALES_INVOICES_DEBIT_NOTES_CREATE"),
    ),
    RoutePermission::new(
        "GET",
        "/api/invoices/*/debit-notes",
        Some("SALES_INVOICES_DEBIT_NOTES_VIEW_LIST"),
    ),
    RoutePermission::new(
        "GET",
        "/api/invoices/*/debit-notes/*",
        Some("SALES_INVOICES_DEBIT_NOTES_VIEW_DETAIL"),
    ),
    RoutePermission::new(
        "DELETE",
        "/api/invoices/*/debit-notes/*",
        Some("SALES_INVOICES_DEBIT_NOTES_DELETE"),
    ),
    RoutePermission::new("GET", "/api/credit-notes", Some("SALES_INVOICES_CREDIT_NOTES_VIEW_LIST")),
    RoutePermission::new("POST", "/api/credit-notes", Some("SALES_INVOICES_CREDIT_NOTES_CREATE")),
    RoutePermission::new("GET", "/api/credit-notes/*", Some("SALES_INVOICES_CREDIT_NOTES_VIEW_DETAIL")),
    RoutePermission::new("DELETE", "/api/credit-notes/*", Some("SALES_INVOICES_CREDIT_NOTES_DELETE")),
    RoutePermission::new("GET", "/api/debit-notes", Some("SALES_INVOICES_DEBIT_NOTES_VIEW_LIST")),
    RoutePermission::new("POST", "/api/debit-notes", Some("SALES_INVOICES_DEBIT_NOTES_CREATE")),
    RoutePermission::new("GET", "/api/debit-notes/*", Some("SALES_INVOICES_DEBIT_NOTES_VIEW_DETAIL")),
    RoutePermission::new("DELETE", "/api/debit-notes/*", Some("SALES_INVOICES_DEBIT_NOTES_DELETE")),
    RoutePermission::new("GET", "/api/returns", Some("SALES_INVOICES_RETURNS_VIEW_LIST")),
    RoutePermission::new("POST", "/api/returns", Some("SALES_INVOICES_RETURNS_CREATE")),
    RoutePermission::new("GET", "/api/returns/*", Some("SALES_INVOICES_RETURNS_VIEW_DETAIL")),
    RoutePermission::new("PUT", "/api/returns/*/cancel", Some("SALES_INVOICES_RETURNS_DELETE")),
    RoutePermission::new("GET", "/api/reports/returns/*/pdf", Some("SALES_INVOICES_RETURNS_DOWNLOAD_PDF")),
    RoutePermission::new("GET", "/api/reports/returns/pdf", Some("SALES_INVOICES_RETURNS_REPORT_PDF")),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
