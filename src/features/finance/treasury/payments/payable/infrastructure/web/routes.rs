use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use crate::features::finance::treasury::payments::payable::infrastructure::web::{
    supplier_balance_controller, supplier_payment_controller,
};

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
        route.post("/supplier-payments", supplier_payment_controller::create);
        route.post(
            "/supplier-payments/purchases/{purchaseId}/pay",
            supplier_payment_controller::pay_purchase,
        );
        route.post(
            "/supplier-payments/suppliers/{supplierId}/pay-all",
            supplier_payment_controller::pay_all,
        );
        route.post(
            "/supplier-payments/suppliers/{supplierId}/pay-partial",
            supplier_payment_controller::pay_partial,
        );
        route.post("/supplier-payments/{id}/approve", supplier_payment_controller::approve);
        route.post("/supplier-payments/{id}/reject", supplier_payment_controller::reject);
        route.get("/supplier-payments", supplier_payment_controller::get_all);
        route.delete("/supplier-payments/{id}", supplier_payment_controller::delete);

        route.get("/suppliers/{supplierId}/balance", supplier_balance_controller::get);
        route.get(
            "/suppliers/{supplierId}/balance/transactions",
            supplier_balance_controller::transactions,
        );
        route.post(
            "/suppliers/{supplierId}/balance/advance",
            supplier_balance_controller::advance,
        );
        route.post(
            "/suppliers/{supplierId}/balance/refund",
            supplier_balance_controller::refund,
        );
    });
}
