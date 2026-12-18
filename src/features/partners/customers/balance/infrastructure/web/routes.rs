use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use crate::features::partners::customers::balance::infrastructure::web::customer_balance_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
        route.get(
            "/customers/{customerId}/balance",
            customer_balance_controller::get_balance,
        );
        route.get(
            "/customers/{customerId}/balance/transactions",
            customer_balance_controller::get_transactions,
        );
        route.post(
            "/customers/{customerId}/balance/advance",
            customer_balance_controller::create_advance,
        );
        route.post(
            "/customers/{customerId}/balance/refund",
            customer_balance_controller::create_refund,
        );
    });
}
