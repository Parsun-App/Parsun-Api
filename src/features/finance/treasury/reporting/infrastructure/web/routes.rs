use laravel::prelude::*;

use super::permission_middleware::PermissionMiddleware;
use crate::features::finance::treasury::reporting::infrastructure::web::cash_closing_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
        cash_closing_controller::protected_routes(route);
    });
}
