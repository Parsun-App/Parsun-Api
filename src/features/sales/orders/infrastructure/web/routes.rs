use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use super::order_controller;
use crate::features::sales::orders::reporting::infrastructure::web::orders_report_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
            order_controller::protected_routes(route);
            orders_report_controller::protected_routes(route);
    });
}
