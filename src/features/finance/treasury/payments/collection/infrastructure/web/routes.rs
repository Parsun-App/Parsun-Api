use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use crate::features::finance::treasury::payments::collection::infrastructure::web::payment_controller;
use crate::features::finance::treasury::payments::reporting::infrastructure::web::payment_reports_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
        route.post("/payments", payment_controller::create);
        route.get("/payments", payment_controller::get_all);
        route.get("/payments/{id}", payment_controller::get_by_id);
        route.post("/payments/{id}/approve", payment_controller::approve);
        route.post("/payments/{id}/reject", payment_controller::reject);
        route.post("/payments/invoices/{invoiceId}/pay", payment_controller::pay_invoice);
        route.post(
            "/payments/customers/{customerId}/pay-all",
            payment_controller::pay_all_customer_debt,
        );
        route.post(
            "/payments/customers/{customerId}/pay-partial",
            payment_controller::pay_partial_debt,
        );
        route.put("/payments/{id}", payment_controller::update);
        route.delete("/payments/{id}", payment_controller::delete);
        payment_reports_controller::protected_routes(route);
    });
}
