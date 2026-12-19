use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::authorization::infrastructure::web::permission_guard::{RoutePermission, enforce};

const ROUTES: &[RoutePermission] = &[
    RoutePermission::new("GET", "/api/warehouses/stock", Some("INVENTORY_WAREHOUSES_VIEW_STOCK")),
    RoutePermission::new(
        "GET",
        "/api/warehouses/movements",
        Some("INVENTORY_WAREHOUSES_MOVEMENT_HISTORY"),
    ),
    RoutePermission::new(
        "GET",
        "/api/warehouses/*/movements",
        Some("INVENTORY_WAREHOUSES_MOVEMENT_HISTORY"),
    ),
    RoutePermission::new(
        "GET",
        "/api/warehouses/*/stock",
        Some("INVENTORY_WAREHOUSES_VIEW_STOCK"),
    ),
    RoutePermission::new(
        "POST",
        "/api/warehouses/*/stock/entry",
        Some("INVENTORY_WAREHOUSES_RECORD_ENTRY"),
    ),
    RoutePermission::new(
        "POST",
        "/api/warehouses/*/stock/exit",
        Some("INVENTORY_WAREHOUSES_RECORD_EXIT"),
    ),
    RoutePermission::new(
        "POST",
        "/api/warehouses/*/stock/adjustment",
        Some("INVENTORY_WAREHOUSES_RECORD_ADJUSTMENT"),
    ),
    RoutePermission::new(
        "POST",
        "/api/warehouses/*/stock/transfer",
        Some("INVENTORY_WAREHOUSES_RECORD_TRANSFER"),
    ),
    RoutePermission::new(
        "PUT",
        "/api/products/*/stock/minimums",
        Some("INVENTORY_WAREHOUSES_RECORD_ENTRY"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/inventory/stock/pdf",
        Some("INVENTORY_WAREHOUSES_REPORT_STOCK"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/inventory/stock/excel",
        Some("INVENTORY_WAREHOUSES_REPORT_STOCK"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/inventory/movements/pdf",
        Some("INVENTORY_WAREHOUSES_REPORT_MOVEMENTS"),
    ),
    RoutePermission::new(
        "GET",
        "/api/reports/inventory/movements/excel",
        Some("INVENTORY_WAREHOUSES_REPORT_MOVEMENTS"),
    ),
];

pub struct PermissionMiddleware;

impl Middleware for PermissionMiddleware {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        enforce(ROUTES, request, next).await
    }
}
