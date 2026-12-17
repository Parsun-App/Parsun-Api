use super::permission_middleware::PermissionMiddleware;
use laravel::prelude::*;

use super::audit_controller;

pub fn public_routes(_route: &mut Router) {}

pub fn protected_routes(route: &mut Router) {
    route.middleware(PermissionMiddleware).group(|route| {
            route.get("/audit-events", audit_controller::find);
            route.get("/audit-events/filter-options", audit_controller::filter_options);
            route.get("/audit-events/{id}", audit_controller::get);
    });
}
