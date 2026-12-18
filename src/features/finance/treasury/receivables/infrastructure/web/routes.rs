use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use crate::features::finance::treasury::receivables::infrastructure::web::receivables_controller;
use crate::features::finance::treasury::receivables::reporting::infrastructure::web::receivables_reports_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
        route.get("/receivables/summary", receivables_controller::get_summary);
        route.get(
            "/receivables/customers",
            receivables_controller::get_customers_with_debt,
        );
        route.get("/receivables/customers/{id}", receivables_controller::get_customer_debt);
        route.get(
            "/receivables/customers/{id}/invoices",
            receivables_controller::get_customer_invoices,
        );
        route.get(
            "/receivables/payments/pending",
            receivables_controller::get_pending_payments,
        );
        route.get(
            "/receivables/payments/history",
            receivables_controller::get_payment_history,
        );
        route.get(
            "/receivables/customers/{id}/payment-history",
            receivables_controller::get_customer_payment_history,
        );
        receivables_reports_controller::protected_routes(route);
    });
}
