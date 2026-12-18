use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use crate::features::finance::treasury::payables::infrastructure::web::payables_controller;
use crate::features::finance::treasury::payables::reporting::infrastructure::web::payables_reports_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
        route.get("/payables/summary", payables_controller::get_summary);
        route.get("/payables/suppliers", payables_controller::get_suppliers);
        route.get("/payables/suppliers/{id}", payables_controller::get_supplier);
        route.get(
            "/payables/suppliers/{id}/purchases",
            payables_controller::get_supplier_purchases,
        );
        route.get("/payables/payments/history", payables_controller::get_payment_history);
        route.get(
            "/payables/suppliers/{id}/payment-history",
            payables_controller::get_supplier_payment_history,
        );
        payables_reports_controller::protected_routes(route);
    });
}
