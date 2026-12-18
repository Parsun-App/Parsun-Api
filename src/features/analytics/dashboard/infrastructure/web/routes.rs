use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use crate::features::analytics::dashboard::infrastructure::web::dashboard_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
        route.get("/dashboard/summary", dashboard_controller::get_summary);
        route.get("/dashboard/monthly-sales", dashboard_controller::get_monthly_sales);
        route.get("/dashboard/profit-summary", dashboard_controller::get_profit_summary);
        route.get("/dashboard/top-products", dashboard_controller::get_top_products);
        route.get("/dashboard/top-customers", dashboard_controller::get_top_customers);
        route.get("/dashboard/recent-activity", dashboard_controller::get_recent_activity);
        route.get(
            "/dashboard/invoice-due-schedule",
            dashboard_controller::get_invoice_due_schedule,
        );
        route.get(
            "/dashboard/purchase-due-schedule",
            dashboard_controller::get_purchase_due_schedule,
        );
    });
}
