use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use crate::features::partners::customers::credit::infrastructure::web::customer_credit_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
        route.get(
            "/customers/credit/overdue",
            customer_credit_controller::get_overdue_invoices,
        );
        route.get(
            "/customers/{customerId}/credit",
            customer_credit_controller::get_credit_status,
        );
    });
}
